//! How the allocator is made of the C files of mimalloc (`src/mimalloc.rs`): the parts it is compiled in, the flags, and for
//! which machine a C compiler makes it.
//!
//! `build.rs` makes it once where `sg` itself is built, and `sg` brings it ready (choice 4620); `cc::allocator` takes that one, or
//! makes one where it does not fit. Both do it with what is here.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::Command;

/// What stands in front of a part on Linux. In front of the one that asks the system for memory: which pages those are (choice 4436).
/// In front of the one that each program with a block has, with a C library that is not glibc: the functions for memory and the large
/// blocks (choice 4595).
pub(crate) const BEFORE: [(&str, &str); 2] = [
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

/// How far it is optimised, and how far the parts of it that a program is seldom in: to little code.
const LEVEL: &str = "-O2";
const SMALL: &str = "-Os";

/// The flags of a build for release that reach the allocator, where nobody gave another after `--`: the one `sg` brings is made with
/// these, and fits where there is none besides.
pub(crate) const OWN: &[&str] = &[
    "-std=c11",
    LEVEL,
    "-ffp-contract=off",
    #[cfg(target_os = "linux")]
    "-fstack-clash-protection",
    // Code that may be placed anywhere goes into a program that is and into one that is not.
    #[cfg(target_os = "linux")]
    "-fPIE",
    #[cfg(not(windows))]
    "-pthread",
    #[cfg(windows)]
    "-fms-runtime-lib=static",
];

/// The system the one `sg` brings is made for on macOS (11.0), the first with Apple's processors: the linker says of an object made
/// for a newer one than the program that it is.
pub(crate) const OLDEST_MACOS: u32 = 110_000;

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

/// The parts it is compiled in: those of `whole`, its `src/static.c`, which takes in all of its C, with the files of one each. On
/// Windows, where a program is given one object of it, the whole.
pub(crate) fn parts(whole: &str, linux: bool) -> Vec<Part> {
    if cfg!(windows) {
        return vec![Part { path: "src/static.c".to_string(), text: whole.to_string(), seldom: false }];
    }
    let before = |one: &str| BEFORE.iter().filter(|(part, _)| linux && *part == one).map(|(_, text)| *text).collect::<String>();
    let text = |one: &str| before(one) + &whole.lines().filter(|line| part_of(line).is_none_or(|part| part == one)).flat_map(|line| [line, "\n"]).collect::<String>();
    PARTS.iter().map(|(name, _, seldom)| Part { path: format!("src/part-{name}.c"), text: text(name), seldom: *seldom }).collect()
}

/// The part of the file of C that a line of `src/static.c` takes in.
pub(crate) fn part_of(line: &str) -> Option<&'static str> {
    let file = line.strip_prefix("#include \"")?;
    PARTS.iter().find(|(_, starts, _)| starts.iter().any(|start| file.starts_with(start))).map(|(name, _, _)| *name)
}

/// All it is made of besides the flags of a build: the words `FLAGS`, and each of the `files` and the parts, by its path and its text.
pub(crate) fn made_of<'a>(files: &'a [(&'a str, &'a str)], parts: &'a [Part]) -> impl Iterator<Item = &'a str> {
    let parts = parts.iter().flat_map(|part| [if part.seldom { SMALL } else { LEVEL }, &*part.path, &*part.text]);
    FLAGS.iter().copied().chain(parts).chain(files.iter().flat_map(|(path, text)| [*path, *text]))
}

/// Makes it as the file `made`, in the folder `top`: a library, or on Windows an object. `run` runs a command, and gives what it said
/// where it did not end well.
pub(crate) fn make(compiler: &OsStr, flags: &[OsString], files: &[(&str, &str)], parts: &[Part], top: &Path, made: &Path, run: impl Fn(&mut Command) -> Result<(), String> + Sync) -> Result<(), String> {
    for (path, text) in files.iter().copied().chain(parts.iter().map(|part| (&*part.path, &*part.text))) {
        let path = top.join(path);
        std::fs::create_dir_all(path.parent().unwrap_or(top)).and_then(|()| std::fs::write(&path, text)).map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    }
    let object = |part: &Part| -> Result<PathBuf, String> {
        let object = top.join(&part.path).with_extension("o");
        let mut compile = Command::new(compiler);
        compile.args(flags.iter().map(|flag| if part.seldom && flag == LEVEL { SMALL.as_ref() } else { flag.as_os_str() })).args(FLAGS);
        // Its own folders come first, whatever a variable of the environment adds.
        compile.arg("-I").arg(top.join("include")).arg("-I").arg(top.join("src")).arg("-c").arg("-o").arg(&object).arg(top.join(&part.path));
        run(&mut compile).map(|()| object)
    };
    let objects = std::thread::scope(|scope| {
        let object = &object;
        let each: Vec<_> = parts.iter().map(|part| scope.spawn(move || object(part))).collect();
        each.into_iter().map(|part| part.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))).collect::<Result<Vec<_>, _>>()
    })?;
    if cfg!(windows) {
        return std::fs::copy(&objects[0], made).map(|_| ()).map_err(|error| format!("cannot write {}: {error}", made.display()));
    }
    run(Command::new("ar").arg("rcs").arg(made).args(&objects))
}

/// What a C compiler is given to say which names it defines, its input being empty (`place`); on Linux with those of its C library.
pub(crate) const NAMES: &[&str] = &[
    "-dM",
    "-E",
    #[cfg(target_os = "linux")]
    "-include",
    #[cfg(target_os = "linux")]
    "features.h",
    "-x",
    "c",
    "-",
];

/// Where an object goes that a C compiler makes, by the `names` it defines: the system and its C library, the processor and which
/// instructions every one of its kind has, how long a pointer is. An object made for another place may be linked and yet be wrong: a
/// lock of glibc on Arm is 48 bytes, one of musl 40, and both compilers call themselves by the same name. GCC and Clang are two
/// places too: the program and its allocator are quicker by one of them. None where that is not known.
pub(crate) fn place(names: &str) -> Option<String> {
    const TELLING: [&str; 24] = [
        "__linux__", "__ANDROID__", "__APPLE__", "_WIN32", "__MINGW32__", "_DLL", "__GLIBC__", "__UCLIBC__", "__clang__", "__x86_64__", "__aarch64__", "__arm64e__", "__SIZEOF_POINTER__", "__BYTE_ORDER__", "__SSE3__",
        "__SSE4_2__", "__AVX__", "__AVX2__", "__AVX512F__", "__ARM_ARCH", "__ARM_FEATURE_ATOMICS", "__ARM_FEATURE_SVE", "__SANITIZE_ADDRESS__", "__SANITIZE_THREAD__",
    ];
    let value = |name: &str| names.lines().find_map(|line| line.strip_prefix("#define ")?.strip_prefix(name)?.strip_prefix(' '));
    let known = |names: &[&str]| names.iter().any(|name| value(name).is_some());
    if !known(&["__linux__", "__APPLE__", "_WIN32"]) || !known(&["__x86_64__", "__aarch64__"]) {
        return None;
    }
    if known(&["__APPLE__"]) && !value("__ENVIRONMENT_MAC_OS_X_VERSION_MIN_REQUIRED__").and_then(|oldest| oldest.parse::<u32>().ok()).is_some_and(|oldest| oldest >= OLDEST_MACOS) {
        return None;
    }
    let told: Vec<String> = TELLING.iter().filter_map(|name| Some(format!("{name}={}", value(name)?.trim()))).collect();
    Some(told.join(" "))
}

#[cfg(test)]
mod tests {
    use super::place;

    /// Compilers whose objects do not go together have two places, though both may call themselves by one name: `musl-gcc` says it
    /// is the GCC of a system with glibc.
    #[test]
    fn a_place_is_told_by_the_names_a_compiler_defines() {
        let defined = |names: &[&str]| names.iter().map(|name| format!("#define {name}\n")).collect::<String>();
        let glibc = ["__linux__ 1", "__aarch64__ 1", "__SIZEOF_POINTER__ 8", "__ARM_ARCH 8", "__GLIBC__ 2", "__GLIBC_MINOR__ 39", "__VERSION__ \"13.3.0\""];
        let known = place(&defined(&glibc)).unwrap();
        assert_eq!(known, "__linux__=1 __GLIBC__=2 __aarch64__=1 __SIZEOF_POINTER__=8 __ARM_ARCH=8");
        // Another version of the compiler and of its C library is no other place.
        assert_eq!(place(&defined(&[&glibc[..5], &["__GLIBC_MINOR__ 31", "__VERSION__ \"9.4.0\""]].concat())), Some(known.clone()));
        let others = [&glibc[..4], &[&glibc[..], &["__clang__ 1"]].concat(), &[&glibc[..], &["__ARM_FEATURE_ATOMICS 1"]].concat(), &[&glibc[..2], &["__SIZEOF_POINTER__ 4"], &glibc[3..]].concat()].map(|names| place(&defined(names)).unwrap());
        for (at, other) in others.iter().enumerate() {
            assert!(*other != known && !others[..at].contains(other), "{other}");
        }
        for unknown in [&["__linux__ 1", "__riscv 1"][..], &["__aarch64__ 1"], &["__APPLE__ 1", "__aarch64__ 1", "__ENVIRONMENT_MAC_OS_X_VERSION_MIN_REQUIRED__ 101500"], &[]] {
            assert_eq!(place(&defined(unknown)), None, "{unknown:?}");
        }
        assert!(place(&defined(&["__APPLE__ 1", "__aarch64__ 1", "__ENVIRONMENT_MAC_OS_X_VERSION_MIN_REQUIRED__ 150000"])).is_some());
    }
}
