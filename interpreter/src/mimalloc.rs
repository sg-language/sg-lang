//! The allocator a release build gives a program: mimalloc (choices 4067, 4077).
//!
//! The files of `src/runtime/mimalloc/` are those of one version of mimalloc, byte for byte;
//! `SHA256SUMS` there holds the hash of each, and the test of this file holds them to it. `sg build`
//! takes the library of them that `build.rs` made (`READY`), or writes them out, compiles them once for a compiler and its flags, and
//! keeps that (`cc::allocator`). The runtime then takes and gives back the blocks of SG's values there
//! (`SG_MIMALLOC` in `core.c`).

include!(concat!(env!("OUT_DIR"), "/mimalloc_files.rs"));

use crate::allocator::Part;

/// A library that `sg` brings: where it goes (`allocator::place`), the sum of what it was made of and of what came out, and the file.
pub(crate) struct Ready {
    pub place: &'static str,
    pub sum: &'static str,
    pub library: &'static [u8],
}

/// The licence of the files (MIT), which `sg help licenses` prints.
pub const LICENSE: &str = include_str!("runtime/mimalloc/LICENSE");

/// The parts it is compiled in on this system (`src/allocator.rs`).
pub(crate) fn parts() -> Vec<Part> {
    parts_on(cfg!(target_os = "linux"))
}

fn parts_on(linux: bool) -> Vec<Part> {
    let whole = FILES.iter().find(|(path, _)| *path == "src/static.c").map_or("", |(_, text)| text);
    crate::allocator::parts(whole, linux)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(not(windows))]
    use crate::allocator::{part_of, BEFORE};

    /// Each file of C that `src/static.c` takes in is in one part, and all else of it in each.
    #[test]
    #[cfg(not(windows))]
    fn the_parts_are_the_whole() {
        let whole = FILES.iter().find(|(path, _)| *path == "src/static.c").unwrap().1;
        let parts = parts_on(false);
        for line in whole.lines() {
            let times = |text: &str| text.lines().filter(|other| *other == line).count();
            let found: usize = parts.iter().map(|part| times(&part.text)).sum();
            let each = if line.contains(".c\"") { 1 } else { parts.len() };
            assert_eq!(found, times(whole) * each, "{line}");
        }
        for part in &parts {
            assert!(part.text.lines().any(|line| part_of(line).is_some()), "nothing in {}", part.path);
        }
    }

    /// What is SG's own on Linux stands in front of one part each: a function in two would be given twice, and what `mimalloc_pages.h`
    /// keeps in mind of the pages would be two halves of it. So all that asks the system for pages is where that stands.
    #[test]
    #[cfg(not(windows))]
    fn what_stands_before_a_part_is_in_it_alone() {
        let (plain, linux) = (parts_on(false), parts_on(true));
        for (part, text) in BEFORE {
            let holding: Vec<&str> = linux.iter().filter(|one| one.text.contains(text)).map(|one| &*one.path).collect();
            assert_eq!(holding, [format!("src/part-{part}.c")], "the text that begins {:?}", text.lines().next());
        }
        for (one, other) in plain.iter().zip(&linux) {
            assert!(one.path == other.path && other.text.ends_with(&one.text), "{}", one.path);
        }
        for (path, text) in FILES.iter().filter(|(path, _)| path.starts_with("src/")) {
            assert!(path.starts_with("src/prim/") || !["madvise(", "mprotect("].iter().any(|call| text.contains(call)), "{path} asks for pages without `mimalloc_pages.h`");
        }
    }

    /// Every file is the one `SHA256SUMS` names, byte for byte, and it names no other: a file of
    /// mimalloc changes only with its line there (choice 4067).
    #[test]
    fn the_files_are_those_of_the_version() {
        let sums = include_str!("runtime/mimalloc/SHA256SUMS");
        let listed: Vec<(&str, &str)> = sums.lines().map(|line| line.split_once("  ").expect("a hash, two spaces, a path")).collect();
        let mut files: Vec<(&str, &str)> = FILES.to_vec();
        files.push(("LICENSE", LICENSE));
        files.sort();
        assert_eq!(listed.iter().map(|(_, path)| *path).collect::<Vec<_>>(), files.iter().map(|(path, _)| *path).collect::<Vec<_>>(), "`SHA256SUMS` names the files of `src/runtime/mimalloc/`, in order");
        for ((sum, path), (_, text)) in listed.iter().zip(&files) {
            let mut hash = crate::sha256::Sha256::default();
            hash.update(text.as_bytes());
            assert_eq!(*sum, crate::sha256::hex(&hash.finish()), "{path} is not the file `SHA256SUMS` names");
        }
        let version = FILES.iter().find(|(path, _)| *path == "include/mimalloc.h").unwrap().1;
        assert!(version.contains("#define MI_MALLOC_VERSION 30702 "), "the version the README names");
    }
}
