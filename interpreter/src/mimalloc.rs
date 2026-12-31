//! The allocator a release build gives a program: mimalloc (choices 4067, 4077).
//!
//! The files of `src/runtime/mimalloc/` are those of one version of mimalloc, byte for byte;
//! `SHA256SUMS` there holds the hash of each, and the test of this file holds them to it. `sg build`
//! writes them out, compiles them once for a compiler and its flags, and keeps the object
//! (`cc::allocator`). The runtime then takes and gives back the blocks of SG's values there
//! (`SG_MIMALLOC` in `core.c`).

include!(concat!(env!("OUT_DIR"), "/mimalloc_files.rs"));

/// The licence of the files (MIT), which `sg help licenses` prints.
pub const LICENSE: &str = include_str!("runtime/mimalloc/LICENSE");

/// What stands in front of a part on Linux. In front of the one that asks the system for memory: which pages those are (choice 4436).
/// In front of the one that each program with a block has, with a C library that is not glibc: the functions for memory and the large
/// blocks (choice 4595).
const BEFORE: [(&str, &str); 2] = [
    ("prim", include_str!("runtime/mimalloc_pages.h")),
    ("alloc", concat!("#include <features.h>\n#ifndef __GLIBC__\n", include_str!("runtime/musl_memory.h"), "#endif\n")),
];

/// How it is compiled: as its own build for release does, without its profiler, and reading no
/// variable of the environment, since the memory of a program of SG is not for who starts it to
/// set. On Windows it is compiled as C++, as its own build does there: its C asks for
/// functions that only Microsoft's compiler has.
pub(crate) const FLAGS: &[&str] = &[
    #[cfg(not(windows))]
    "-std=gnu11",
    #[cfg(windows)]
    "-xc++",
    #[cfg(windows)]
    "-std=c++17",
    // Microsoft's headers of C++ refuse a clang older than the one they were tested with, though
    // the little asked of them here (`<atomic>` and four small ones) needs nothing newer.
    #[cfg(windows)]
    "-D_ALLOW_COMPILER_AND_STL_VERSION_MISMATCH",
    "-w",
    "-DNDEBUG",
    "-DMI_BUILD_RELEASE",
    "-DMI_DEBUG=0",
    "-DMI_PROFILE=0",
    "-DMI_NO_GETENV=1",
    // On Linux it takes what it reserved piece by piece, so that `runtime/mimalloc_pages.h` sees each (choice 4436).
    #[cfg(target_os = "linux")]
    "-DMI_DEFAULT_ARENA_EAGER_COMMIT=0",
    "-fvisibility=hidden",
    "-ffunction-sections",
    "-fdata-sections",
];

/// A part of it that is compiled beside the others.
pub(crate) struct Part {
    /// The file that is compiled, and its C.
    pub path: String,
    pub text: String,
    /// A program is seldom in it: when it starts, when a thread begins or ends, when the system is asked for memory.
    pub seldom: bool,
}

/// The parts by what the paths of their files begin with, the one that takes longest first, and whether a program is seldom in what is
/// there. The functions of a folder call each other most. The page map is asked for each block that is given back (`mi_is_in_heap_region`).
const PARTS: [(&str, &[&str], bool); 6] = [
    ("alloc", &["alloc/", "heap/page-map.c"], false),
    ("arena", &["arena/"], false),
    ("util", &["util/"], true),
    ("heap", &["heap/"], true),
    ("prim", &["prim/"], true),
    ("profile", &["profile/"], true),
];

/// The parts it is compiled in: `src/static.c`, which takes in all of its C, with the files of one each. On Windows, where a
/// program is given one object of it, the whole.
pub(crate) fn parts() -> Vec<Part> {
    parts_on(cfg!(target_os = "linux"))
}

fn parts_on(linux: bool) -> Vec<Part> {
    let whole = FILES.iter().find(|(path, _)| *path == "src/static.c").map_or("", |(_, text)| text);
    if cfg!(windows) {
        return vec![Part { path: "src/static.c".to_string(), text: whole.to_string(), seldom: false }];
    }
    let before = |one: &str| BEFORE.iter().filter(|(part, _)| linux && *part == one).map(|(_, text)| *text).collect::<String>();
    let text = |one: &str| before(one) + &whole.lines().filter(|line| part_of(line).is_none_or(|part| part == one)).flat_map(|line| [line, "\n"]).collect::<String>();
    PARTS.iter().map(|(name, _, seldom)| Part { path: format!("src/part-{name}.c"), text: text(name), seldom: *seldom }).collect()
}

/// The part of the file of C that a line of `src/static.c` takes in.
fn part_of(line: &str) -> Option<&'static str> {
    let file = line.strip_prefix("#include \"")?;
    PARTS.iter().find(|(_, starts, _)| starts.iter().any(|start| file.starts_with(start))).map(|(name, _, _)| *name)
}

#[cfg(test)]
mod tests {
    use super::*;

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
