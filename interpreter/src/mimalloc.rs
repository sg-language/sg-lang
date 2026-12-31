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

/// Compiled in front of the files on Linux: which pages it asks the system for (choice 4436), and with a C library
/// that is not glibc the functions for memory and the large blocks (choice 4595).
pub(crate) const PAGES: (&str, &str) = (
    "mimalloc_pages.h",
    concat!(include_str!("runtime/mimalloc_pages.h"), "#include <features.h>\n#ifndef __GLIBC__\n", include_str!("runtime/musl_memory.h"), "#endif\n"),
);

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
    // On Linux it takes what it reserved piece by piece, so that `mimalloc_pages.h` sees each (choice 4436).
    #[cfg(target_os = "linux")]
    "-DMI_DEFAULT_ARENA_EAGER_COMMIT=0",
    "-fvisibility=hidden",
    "-ffunction-sections",
    "-fdata-sections",
];

#[cfg(test)]
mod tests {
    use super::*;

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
