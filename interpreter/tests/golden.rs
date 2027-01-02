//! Runs every `.sg` file and compares the output with the `.out` file next to it.
//! `.out`: what the program printed, followed by the error or panic message if any.
//! To regenerate the expected outputs: `UPDATE_GOLDEN=1 cargo test`

use std::path::{Path, PathBuf};

mod common;

/// How many programs the tests of this file build or run at once: one on each thread of the
/// machine.
fn threads() -> usize {
    std::thread::available_parallelism().map_or(4, |count| count.get())
}

/// A place among the programs that build or run at once. The tests of this file run side by side,
/// in one process under `cargo test` and each in a process of its own under `cargo nextest`
/// (choice 3757), and they share these places: together they still build or run no more programs
/// at once than the machine has threads, so a program that waits for a time is not kept from the
/// processor by a crowd. A place is the lock on one of the files `target/slots/0` to `n - 1`,
/// held until the slot is dropped, by a panic too.
struct Slot {
    _held: std::fs::File,
}

impl Slot {
    fn take() -> Slot {
        static FOLDER: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
        let folder = FOLDER.get_or_init(|| {
            let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("slots");
            std::fs::create_dir_all(&folder).unwrap();
            folder
        });
        let places = threads();
        // Each thread tries the places from one of its own, so that they do not all ask the
        // same place first.
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let first = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + std::process::id() as usize;
        loop {
            for at in 0..places {
                let path = folder.join(((first + at) % places).to_string());
                let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
                match file.try_lock() {
                    Ok(()) => return Slot { _held: file },
                    Err(std::fs::TryLockError::WouldBlock) => {}
                    Err(std::fs::TryLockError::Error(error)) => panic!("{}: not locked: {error}", path.display()),
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
}

/// Says at once, past the capture of the test's output, what a run would otherwise keep to itself
/// until it ends: a program that took long, or one that was killed. A run cancelled from outside, as
/// CI cancels a job past its limit, then still shows where its time went.
fn note_now(line: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stderr(), "{line}");
}

/// A program of the tests that takes this long is named as it ends (see `in_parallel`).
const SLOW_SECONDS: u64 = 60;

/// Whether `path` is one of the programs that take the longest to build and run, in the folders of
/// the tests of `std`: those of the server lane (`http`, `tls`), built from about ten
/// megabytes of C each (`LARGE_C`), many of them over a minute with the sanitizers on CI, and those
/// of cryptography (`crypto`), whose vectors take the interpreter up to two minutes on Windows.
fn takes_long(path: &Path) -> bool {
    in_library(path) && path.parent().and_then(Path::file_name).is_some_and(|folder| ["crypto", "http", "tls"].iter().any(|long| folder == *long))
}

/// The programs that take the longest each, two to four minutes on Linux on CI, built or
/// interpreted: first of all in `longest_first`, so that `this_shard` gives each to a part of its
/// own. In the order of their names, two or three of them fell in one part, which took 18 minutes
/// where the others took 8 to 14.
const LONGEST: [&str; 3] = ["ok_gzip_reader", "ok_process_pipes_both_ways", "ok_limbo"];

/// `files` with those that take long first, each kind in its own order (choice 3756): `this_shard`
/// shares the long ones out evenly among the parts, and each part starts them first, so that the
/// last programs of a part are short ones and its threads end about together. The `LONGEST` come
/// before all others, one in each of the first parts.
fn longest_first(mut files: Vec<PathBuf>) -> Vec<PathBuf> {
    files.sort_by_key(|path| {
        let longest = LONGEST.iter().position(|name| path.file_stem().is_some_and(|stem| stem == *name));
        (longest.unwrap_or(LONGEST.len()), !takes_long(path))
    });
    files
}

/// The part of the programs of `golden` and `compiled` that this run takes, from
/// `GOLDEN_SHARD=k/n` (choice 3756): the k-th of every n, in the order the test lists them, the
/// longest first (`longest_first`), so that the programs of one kind are shared out evenly among
/// the parts. CI runs the n parts on n machines at once; without it, all of them run.
fn this_shard<T>(items: Vec<T>) -> Vec<T> {
    let Some(given) = std::env::var_os("GOLDEN_SHARD") else { return items };
    let given = given.to_string_lossy().into_owned();
    let part = given.split_once('/').and_then(|(part, parts)| Some((part.trim().parse::<usize>().ok()?, parts.trim().parse::<usize>().ok()?)));
    let Some((part, parts)) = part.filter(|&(part, parts)| (1..=parts).contains(&part)) else {
        panic!("GOLDEN_SHARD is {given:?}: it is k/n, the k-th part of n, k from 1 to n");
    };
    let all = items.len();
    let kept: Vec<T> = items.into_iter().enumerate().filter(|(at, _)| at % parts == part - 1).map(|(_, item)| item).collect();
    eprintln!("GOLDEN_SHARD {part}/{parts}: {} of the {all} programs", kept.len());
    kept
}

/// `work` on each of `items`, several at a time (see `Slot`). What each gives comes back in the
/// order of `items`, so a report reads the same as one of a run one by one. One that
/// takes `SLOW_SECONDS` or more is named as it ends.
fn in_parallel<T: Sync + std::fmt::Debug, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let results: std::sync::Mutex<Vec<Option<R>>> = std::sync::Mutex::new(items.iter().map(|_| None).collect());
    std::thread::scope(|scope| {
        for _ in 0..threads().min(items.len()) {
            scope.spawn(|| loop {
                let at = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(item) = items.get(at) else { break };
                let done = {
                    let _slot = Slot::take();
                    let started = std::time::Instant::now();
                    let done = work(item);
                    let took = started.elapsed();
                    if took.as_secs() >= SLOW_SECONDS {
                        note_now(&format!("slow: {item:?} took {} s", took.as_secs()));
                    }
                    done
                };
                results.lock().unwrap()[at] = Some(done);
            });
        }
    });
    results.into_inner().unwrap().into_iter().map(|done| done.unwrap()).collect()
}


/// `PATH` as the tests of other programs see it: the folder of `sg-test-tool` (`tests/tool`) first,
/// the program they start in place of `sh`, `cat` and their kin, which Windows does not have. It
/// is built once for a run of the tests, with `sg build`; a test that needs it fails when it cannot
/// be built.
fn tool_path() -> std::ffi::OsString {
    static PATH: std::sync::OnceLock<std::ffi::OsString> = std::sync::OnceLock::new();
    PATH.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let folder = root.join("target").join("tool");
        common::once_for_the_run(&folder, || {
            let built = std::process::Command::new(env!("CARGO_BIN_EXE_sg"))
                .arg("build")
                .arg(root.join("tests").join("tool").join("main.sg"))
                .arg("-o")
                .arg(folder.join("sg-test-tool"))
                .output()
                .unwrap();
            assert!(built.status.success(), "sg-test-tool, which the tests of other programs start, could not be built:\n{}{}", String::from_utf8_lossy(&built.stdout), String::from_utf8_lossy(&built.stderr));
        });
        let mut folders = vec![folder];
        folders.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
        std::env::join_paths(folders).unwrap()
    })
    .clone()
}

/// What a program is given besides its source: the words of its command line, one on each
/// line of the `.args` file next to it, and its input, the `.in` file. `{dir}` in a word is a
/// folder of its own that the program can write into; the folder is written back as `{dir}`
/// in what the program prints.
struct Given {
    args: Vec<String>,
    input: Vec<u8>,
    dir: PathBuf,
}

fn given(path: &Path, work: &Path) -> Given {
    let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
    let dir = work.join(&stem);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let args = match std::fs::read_to_string(path.with_extension("args")) {
        Ok(text) => text.lines().map(|line| line.replace("{dir}", &dir.display().to_string())).collect(),
        Err(_) => Vec::new(),
    };
    let input = std::fs::read(path.with_extension("in")).unwrap_or_default();
    Given { args, input, dir }
}

/// The folder of the programs that test the modules inside `std` (choice 2964): a folder for
/// each module, `tests/std/json`, with programs of one file, as `tests/cases` has, each naming the
/// module with `use std.json`.
fn library_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("std")
}

/// The programs of one file that test the modules inside `std`.
fn library_cases() -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(library_root()).unwrap() {
        let Ok(tests) = std::fs::read_dir(entry.unwrap().path()) else { continue };
        for test in tests {
            let path = test.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "sg") {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

/// Whether `path` is a program that tests a module inside `std`: read from its folder, and its
/// path written from the folder of those tests (`json/ok_json.sg`).
fn in_library(path: &Path) -> bool {
    path.starts_with(library_root())
}

/// The output a program is held to: `name.out`, or on Windows `name.windows.out` where the output
/// is not the same there (a path written with `\`). On Windows on Arm `name.windows-arm64.out`
/// comes first: there a panic under a group ends the process (`PANIC_ISOLATES`, choice 2631).
fn golden_of(out: &Path) -> PathBuf {
    if cfg!(windows) {
        let stem = out.file_stem().unwrap().to_string_lossy();
        let arm = out.with_file_name(format!("{stem}.windows-arm64.out"));
        if cfg!(target_arch = "aarch64") && arm.exists() {
            return arm;
        }
        let windows = out.with_file_name(format!("{stem}.windows.out"));
        if windows.exists() {
            return windows;
        }
    }
    out.to_path_buf()
}

/// Where `UPDATE_GOLDEN=1` writes the output of a program: on Windows into `name.windows.out`
/// when it is not what `name.out` holds (and that file goes when it is).
fn write_golden(out: &Path, actual: &str) {
    if cfg!(windows) {
        let stem = out.file_stem().unwrap().to_string_lossy();
        let windows = out.with_file_name(format!("{stem}.windows.out"));
        match std::fs::read_to_string(out).is_ok_and(|common| common == actual) {
            true => {
                let _ = std::fs::remove_file(&windows);
            }
            false => std::fs::write(&windows, actual).unwrap(),
        }
        return;
    }
    std::fs::write(out, actual).unwrap();
}

/// A program the tests start gets the default action of `Interrupt`, `Quit`, `Hangup` and
/// `Terminate`, whatever this process was given: a shell that starts `cargo test` in the
/// background (`&`, without job control) has the first two ignored, an ignored signal stays
/// ignored in every program started after it, and a test that sends one (`ok_signals_process`)
/// would then depend on how the tests were started. `cargo nextest` catches `Hangup` and
/// `Terminate` with a handler of three arguments, and macOS keeps that flag across `exec`, where
/// the action goes back to the default: the thread sanitizer's own `sigaction` then took the
/// default for a handler, and `ok_signals_default` under it printed what follows a `Terminate`
/// that must end it. `signal` sets the default with no such flag. They are set back to the
/// default in this process, once, and not in each child between `fork` and `exec`: with nothing
/// to run there, std starts a child with `posix_spawn`, which copies nothing. A `fork` of this
/// process, which holds a stack of 1 GB for each thread of the programs it interprets, was
/// refused with `ENOMEM` on GitHub's Linux.
fn default_signals(command: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(unix)]
    {
        static ONCE: std::sync::Once = std::sync::Once::new();
        extern "C" {
            fn signal(number: i32, handler: usize) -> usize;
        }
        // SAFETY: `signal` with SIG_DFL (0) for SIGHUP, SIGINT, SIGQUIT and SIGTERM changes no
        // memory of Rust's.
        ONCE.call_once(|| unsafe {
            signal(1, 0);
            signal(2, 0);
            signal(3, 0);
            signal(15, 0);
        });
    }
    command
}

/// The exit code is part of what a program did when it is neither 0 nor 1 (1 is also what a
/// panic and an error of `main` end with).
/// The warnings of the C compiler that fail the build of a compiled program: every one of
/// `-Wall -Wextra`, so that C the back end writes badly is seen here and not by a user. One is
/// left on as a warning only: a function nobody calls (`-Wunused-function`). The runtime is a
/// library every program carries, the language's own module comes whole, and SG lets a program
/// have a function it does not call; the C compiler leaves out what is not called.
///
/// gcc's analyses that follow values through the optimiser also see paths that cannot happen.
/// Each one found is listed in `GCC_SEES_WHAT_IS_NOT_THERE` with the program it is in, and is a
/// warning only there: anywhere else it fails the test, as does any other warning there.
fn warnings(stem: &str) -> Vec<String> {
    // `sg build` gives `-Wno-psabi` (choice 2420): GCC's note on x86 that a vector of 32 or 64 bytes
    // goes by value through memory without AVX is not a fault of the C written.
    let mut flags: Vec<String> = ["-Wall", "-Wextra", "-Werror", "-Wno-unused-function", "-Wno-psabi"].iter().map(|flag| flag.to_string()).collect();
    if c_compiler_is_gcc() {
        for (program, warning) in GCC_SEES_WHAT_IS_NOT_THERE {
            if stem == program {
                flags.push(format!("-Wno-error={warning}"));
            }
        }
    }
    flags
}

/// gcc's warnings that are not true of the program they are listed with, and why.
const GCC_SEES_WHAT_IS_NOT_THERE: [(&str, &str); 7] = [
    // `free` on the bytes of a constant text (`"y"`): a text is freed only when its capacity is
    // above 0, and a constant's is 0 (`SG_LIT`); gcc warns on the `free` behind the test. In
    // `ok_with` since `main` runs on a thread of its own (choice 1821), which changed what gcc
    // puts inline.
    ("ok_disposable", "free-nonheap-object"),
    ("ok_with", "free-nonheap-object"),
    // A borrow of a `shared checked` value puts its guard, on the stack, on the value's list,
    // and takes it off again (`sg_unlend`) before the block ends; gcc does not follow it off.
    ("ok_folders", "dangling-pointer"),
    // The same, for what an arm of `?:` lends: it is taken off at the end of the statement, and
    // on the way out of a `try` in it, after a call gcc cannot see into.
    ("ok_checked_arm_lends_for_the_line", "dangling-pointer"),
    // A read of more than 64 KB straight into the buffer, never taken for the 3-byte array
    // the program reads into: the length of the read is the buffer's.
    ("ok_text_blocks", "stringop-overflow"),
    // The same read, in the server of the tests of `examples/curl`, into `buffer[0..length]` of a
    // 256-byte array: a longer window is a panic before the read, which gcc does not follow.
    ("curl", "stringop-overflow"),
    // The name an `is` gives is set where the test of the `if` is true and read there alone. What the test made is dropped
    // between the two, over which GCC 14 does not follow it at `-O1`, without the sanitizers.
    ("ok_is_ends_in_order", "maybe-uninitialized"),
];

/// Whether `cc` is gcc (clang says so in its version).
fn c_compiler_is_gcc() -> bool {
    static IS_GCC: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *IS_GCC.get_or_init(|| {
        if cfg!(windows) {
            return false;
        }
        let version = std::process::Command::new("cc").arg("--version").output().map(|out| String::from_utf8_lossy(&out.stdout).into_owned()).unwrap_or_default();
        !version.contains("clang")
    })
}

/// Whether the programs are built as `sg build --static` builds them, with musl in them, and run (choice 1933):
/// `SG_TEST_STATIC=1`, on Linux. musl has no sanitizers, so `SG_NO_SANITIZERS=1` goes with it.
fn statically() -> bool {
    static ASKED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ASKED.get_or_init(|| {
        let asked = cfg!(target_os = "linux") && std::env::var_os("SG_TEST_STATIC").is_some_and(|value| value == "1");
        assert!(!asked || std::env::var_os("SG_NO_SANITIZERS").is_some(), "SG_TEST_STATIC=1 needs SG_NO_SANITIZERS=1: musl has no sanitizers");
        asked
    })
}

/// Whether the program `name`, read in `sources`, whose C is `code`, is passed over where the programs are built static. One
/// that names a library of C this machine has no archive of for musl is: `sg build --static` refuses it (`cli.rs`). So is the one
/// that has C look up a function by its name while it runs. Which it is, is said in the output.
fn not_static(name: &str, sources: &sg::Sources, code: &str, tests: bool) -> bool {
    let why = match statically() {
        false => return false,
        true if name == "ok_c_callbacks.sg" => "it has no names for `dlsym` to look among",
        true if !sg::emit_c::link_flags(code).is_empty() && sg::missing_library(sources, tests, false).is_some() => "there is no archive here of a library it names",
        true => return false,
    };
    eprintln!("{name}: not built as a static program, {why}");
    true
}

/// The C compiler of the tests: the one `sg build` uses (`cc` on Linux and macOS, Clang on
/// Windows, one that links musl for the programs that are built static), with what it is given on
/// this system before the C file.
fn c_command() -> std::process::Command {
    static COMPILER: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let compiler = COMPILER.get_or_init(|| sg::cc::compiler_of(statically()).unwrap_or_else(|error| panic!("{error}")));
    let mut command = std::process::Command::new(compiler);
    command.args(sg::cc::compile_flags(false, false));
    command
}

/// The C file given to the C compiler, after the flags of a program that unwinds a panic (one with
/// a `TaskGroup`, see `sg::cc::unwind_flags`), as `sg build` gives them.
fn c_input(c_file: &Path) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> = Vec::new();
    if std::fs::read_to_string(c_file).is_ok_and(|code| sg::emit_c::unwinds_in(&code)) {
        args.extend(sg::cc::unwind_flags().into_iter().map(std::ffi::OsString::from));
    }
    args.push(c_file.into());
    args
}

/// What `cc`, which builds a program of the C `code`, gives: with the C files of `std` from the
/// cache, as `sg build` builds it (choice 3519).
fn built(cc: std::process::Command, code: &str) -> std::process::Output {
    ready(cc, code).output().unwrap()
}

/// `cc`, which builds a program of the C `code`, made ready to run: given the C files of `std`
/// from the cache, each an object named by the hash of its C, of the compiler and of its flags.
fn ready(mut cc: std::process::Command, code: &str) -> std::process::Command {
    if let Some(std_c) = sg::cc::apart(&mut cc, code, &std::env::temp_dir()) {
        cc.arg(std_c.file().unwrap_or_else(|error| panic!("{error}")));
    }
    cc
}

/// `cc`, which builds a program of the C `code` in `c_file`, with that C compiled in units, as `sg
/// build` compiles it (choice 4561), run; `release`: as a release build does.
fn in_units(cc: &std::process::Command, c_file: &Path, code: &str, name: &str, release: bool) -> Result<std::process::Output, String> {
    let work = sg::cc::Work::new().unwrap();
    match sg::units::build(cc, code, work.path(), release) {
        Ok(built) => Ok(built.linked(cc, c_file).output().unwrap()),
        Err(sg::units::Not::Asked) => Err(format!("--- {name}: the C compiler rejected it, or it was not built in units")),
        Err(sg::units::Not::Failed(why)) => Err(format!("--- {name}: it was not built in units: {why}")),
    }
}

/// Holds the C in `c_file` to the `warnings` that `cc`, which builds a program of it, is given. The units
/// of a program are compiled with none, since they are written out by the preprocessor and no longer say
/// what is the system's. Clang finds all of them as it reads the text, GCC some only as it optimises.
fn held_to_the_warnings(cc: &std::process::Command, c_file: &Path, name: &str) -> Result<(), String> {
    let mut strict = std::process::Command::new(cc.get_program());
    strict.args(sg::cc::compile_only(cc.get_args()));
    match c_compiler_is_gcc() {
        true => strict.args(["-S", "-o", "/dev/null"]),
        false => strict.arg("-fsyntax-only"),
    };
    let said = strict.arg(c_file).output().unwrap();
    match said.status.success() {
        true => Ok(()),
        false => Err(format!("--- {name}: the C compiler rejected it\n{}", String::from_utf8_lossy(&said.stderr))),
    }
}

/// Whether `compiled` passes over a program that passed before as it is now (choice 3759): on a
/// machine of a person, not on CI (`CI`, which GitHub sets), and not when `GOLDEN_ALL` or
/// `UPDATE_GOLDEN` is set.
fn passes_over() -> bool {
    ["CI", "GOLDEN_ALL", "UPDATE_GOLDEN"].iter().all(|name| std::env::var_os(name).is_none())
}

/// All that a program of `compiled` is built and run from, as a hash: the same hash, the same
/// builds and runs, the same result. Its C, which holds the runtime and what the back end made;
/// each command that builds it, with the compiler, its flags and the objects of `std` it links
/// (named by the hash of their C); the C compiler's own words of its version; what it is given,
/// its words, its input and the files its words name; the output it must give; this file, which
/// runs it and judges it; and the program `sg-test-tool`, which programs start.
fn key_of(code: &str, commands: &[&std::process::Command], expected: &str, unordered: bool, given: &Given) -> String {
    static FIXED: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    let fixed = FIXED.get_or_init(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let compiler = sg::cc::compiler_of(statically()).unwrap_or_else(|error| panic!("{error}"));
        let version = std::process::Command::new(&compiler).arg("--version").output().map(|out| out.stdout).unwrap_or_default();
        let mut fixed = include_bytes!("golden.rs").to_vec();
        fixed.extend(compiler.as_bytes());
        fixed.extend(version);
        fixed.extend(std::fs::read(root.join("tests").join("tool").join("main.sg")).unwrap());
        fixed
    });
    let mut sum = sg::sha256::Sha256::default();
    // Each part after its length, so that no two lists of parts give the same bytes.
    let mut part = |bytes: &[u8]| {
        sum.update(&(bytes.len() as u64).to_le_bytes());
        sum.update(bytes);
    };
    part(fixed);
    part(code.as_bytes());
    for command in commands {
        part(command.get_program().as_encoded_bytes());
        for arg in command.get_args() {
            part(arg.as_encoded_bytes());
        }
        for (name, value) in command.get_envs() {
            part(name.as_encoded_bytes());
            part(value.unwrap_or_default().as_encoded_bytes());
        }
        part(b"end of a command");
    }
    part(expected.as_bytes());
    part(&[u8::from(unordered)]);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for word in &given.args {
        part(word.as_bytes());
        let file = root.join(word);
        if file.is_file() {
            part(&std::fs::read(&file).unwrap());
        }
    }
    part(&given.input);
    sg::sha256::hex(&sum.finish())
}

/// The folders where the libraries of the examples lie on this machine, from `SG_TEST_LIB_DIRS`,
/// as `PATH` lists folders: on the CI of Windows the `lib` and `bin` of vcpkg. Linux and macOS
/// find them where the C compiler looks.
fn test_lib_dirs() -> Vec<PathBuf> {
    std::env::var_os("SG_TEST_LIB_DIRS").map(|dirs| std::env::split_paths(&dirs).filter(|dir| !dir.as_os_str().is_empty()).collect()).unwrap_or_default()
}

/// What links the libraries of a program: the folders of `test_lib_dirs`, then the `-l` of its
/// `extern` blocks. On Windows, which has no `rpath`, their DLLs are copied beside `binary`, as
/// `sg build` copies them.
fn libraries_of(code: &str, binary: &Path) -> Vec<std::ffi::OsString> {
    let dirs = test_lib_dirs();
    let libs = sg::emit_c::link_flags(code);
    if cfg!(windows) {
        for line in sg::link::copy_dlls(&libs, &dirs, binary) {
            assert!(!line.starts_with("warning"), "{line}");
        }
    }
    let mut flags = sg::link::folder_flags(&dirs, !statically());
    flags.extend(libs.into_iter().map(Into::into));
    flags
}

/// What the C compiler is given after the C file to link a program on this system.
fn system_libs(work: &Path) -> Vec<String> {
    let mut flags = sg::cc::link_flags(work).unwrap();
    flags.extend(sg::cc::static_flags(statically()));
    flags
}

/// A program built into `work`: on Windows with `.exe`.
fn program_at(work: &Path, stem: &str) -> PathBuf {
    PathBuf::from(sg::cc::program_file(&work.join(stem).to_string_lossy()))
}

/// Takes away what a program that passed was built into: a whole run makes 3 GB of it. One that
/// failed keeps its files, to be looked at.
fn remove_built(files: &[PathBuf]) {
    for file in files {
        let _ = std::fs::remove_file(file);
        // What a debugger reads lies beside the program: a folder on macOS, a file on Windows.
        let _ = std::fs::remove_dir_all(format!("{}.dSYM", file.display()));
        let _ = std::fs::remove_file(file.with_extension("pdb"));
    }
}

/// The address and the undefined-behaviour sanitizers as this machine has them: both, with
/// their runtime, on Linux and macOS. On Windows each is tried once on a program of a few lines;
/// what it lacks is said in the output, not passed over: the undefined-behaviour check without
/// its runtime stops the program at the fault (`-fsanitize-trap`).
///
/// Built so, the frame of every awaited call has a block of its own, as otherwise only a large one has (choice 4601): each
/// program that awaits runs both ways, and one that touches the frame of a call that has ended is seen.
fn sanitizer_flags(work: &Path) -> Vec<String> {
    static FLAGS: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    FLAGS
        .get_or_init(|| {
            let full = ["-fsanitize=address,undefined", "-fno-sanitize-recover=all", BLOCK_SITES, "-DSG_FRAME_MOST=0"].map(String::from).to_vec();
            if !cfg!(windows) {
                return full;
            }
            // A name of this process's own: `cargo nextest` runs the tests that ask in processes
            // of their own, at once.
            let stem = format!("sanitizer-probe-{}", std::process::id());
            let probe = work.join(format!("{stem}.c"));
            std::fs::write(&probe, "#include <stdio.h>\nint main(void) { int x[2] = { 1, 2 }; printf(\"%d\\n\", x[1]); return 0; }\n").unwrap();
            let address_trap = ["-fsanitize=address", "-fsanitize=undefined", "-fsanitize-trap=undefined", "-DSG_FRAME_MOST=0"].map(String::from).to_vec();
            let trap = ["-fsanitize=undefined", "-fsanitize-trap=undefined", "-DSG_FRAME_MOST=0"].map(String::from).to_vec();
            for (flags, said) in [(full, None), (address_trap, Some("undefined behaviour: checked without its runtime (a fault stops the program)")), (trap, Some("address sanitizer: not on this machine; undefined behaviour: checked without its runtime"))] {
                let out = program_at(work, &stem);
                let built = c_command().args(["-std=c11", "-O1", "-g"]).args(&flags).arg("-o").arg(&out).arg(&probe).output();
                let ran = built.is_ok_and(|built| built.status.success()) && std::process::Command::new(&out).output().is_ok_and(|run| run.status.success());
                if ran {
                    if let Some(said) = said {
                        eprintln!("{said}");
                    }
                    return flags;
                }
            }
            panic!("the C compiler builds no program under the undefined-behaviour sanitizer on this machine");
        })
        .clone()
}

/// How much the C compiler optimizes a build of `code` under the address and undefined-behaviour
/// sanitizers. They find no less in code it does not optimize, and a large C, as a program of
/// HTTP gives (near 10 MB), compiles four times faster so: 3 s in place of 14. A small C stays
/// optimized: it compiles fast either way, and a program of cryptography runs far slower without
/// (RSA's tests of Wycheproof: 53 s in place of 2). Under the thread sanitizer each program is
/// built without optimizing (8 s to 1.4 s for one of HTTP), as its programs compute little.
fn address_level(code: &str) -> &'static str {
    if code.len() >= LARGE_C {
        "-O0"
    } else {
        "-O1"
    }
}

/// The bytes from which the C of a program is large (see `address_level`).
const LARGE_C: usize = 3_000_000;

/// The debugging information of a build under the address and undefined-behaviour sanitizers: the
/// tables of lines alone. What they check is the same, and a report names each frame with its file
/// and line as with `-g`, but GCC no longer tracks every local variable through the optimized code
/// of the checks: the C of a program whose `main` is one long state machine of `async` took 78 s to
/// compile, 29 so, and 40 programs of the tests together 111 s, 53 so. A debugger still shows the
/// lines of such a build, not its variables; the tests of the debugger build their own.
const SANITIZED_DEBUG: &str = "-g1";

/// Given to every build of SG's C under the address or the thread sanitizer: a program that ends
/// with blocks left then tells where each was taken (choice 4089, `sg_left_tell` in `core.c`). A
/// leak that shows once in some thousand runs, on a machine of CI, is found from that one run.
const BLOCK_SITES: &str = "-DSG_BLOCK_SITES";

/// The same for a build without them, which reads the calls from the frames of the stack (choice
/// 4392): GCC leaves the frames out of optimized code for x86-64 unless it is told not to, and
/// Clang leaves out that of a function whose last act is a call.
const BLOCK_SITES_BY_FRAMES: [&str; 3] = [BLOCK_SITES, "-fno-omit-frame-pointer", "-fno-optimize-sibling-calls"];

/// How long a compiled program, or one the interpreter runs in a process of its own, may run in
/// the tests before it is taken for hung: far more than any needs under the sanitizers.
const PROGRAM_SECONDS: u64 = 180;

/// What a started program wrote and how it ended, as `wait_with_output` gives them, but a program
/// that runs longer than `PROGRAM_SECONDS` is killed: the test then fails, and says which, in
/// place of waiting for ever (a lost wake-up of the pool hung `compiled_small_pools` on Linux).
fn wait_within(child: std::process::Child, label: &str) -> std::process::Output {
    wait_or_end(child, label, |child| {
        let _ = child.kill();
    })
}

/// The same, with what ends a program that runs too long.
fn wait_or_end(mut child: std::process::Child, label: &str, end: impl Fn(&mut std::process::Child)) -> std::process::Output {
    use std::io::Read;
    let drain = |pipe: Option<Box<dyn Read + Send>>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut bytes);
            }
            bytes
        })
    };
    let out = drain(child.stdout.take().map(|pipe| Box::new(pipe) as Box<dyn Read + Send>));
    let err = drain(child.stderr.take().map(|pipe| Box::new(pipe) as Box<dyn Read + Send>));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(PROGRAM_SECONDS);
    let mut pause = std::time::Duration::from_millis(1);
    let mut hung = false;
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if std::time::Instant::now() >= deadline {
            end(&mut child);
            hung = true;
            break child.wait().unwrap();
        }
        std::thread::sleep(pause);
        pause = (pause * 2).min(std::time::Duration::from_millis(20));
    };
    let stdout = out.join().unwrap();
    let mut stderr = err.join().unwrap();
    if hung {
        note_now(&format!("{label} has not ended after {PROGRAM_SECONDS} s, and was killed"));
        stderr.extend(format!("[{label}: killed after {PROGRAM_SECONDS} s]\n").bytes());
    }
    std::process::Output { status, stdout, stderr }
}

/// `command` run to its end, or killed after `PROGRAM_SECONDS` (see `wait_within`).
fn output_within(command: &mut std::process::Command, label: &str) -> std::process::Output {
    let child = command.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    wait_within(child, label)
}

fn exit_line(code: Option<i32>) -> String {
    match code {
        Some(0 | 1) => String::new(),
        Some(code) => format!("exit code {code}\n"),
        None => "ended by a signal\n".to_string(),
    }
}

/// Whether the interpreter keeps a cell for each item of a list, as `SG_ITEMS=cells` has it,
/// where it keeps numbers, truths and characters as their bytes (choice 2662).
static CELLS_ALONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The programs running now, by the name of their file, and the signal that one has ended. A
/// program interpreted inside this process and the same program compiled run in the one folder
/// the tests run in, at the same time when `golden` and `compiled` reach it together: a program
/// that names a file of its own there, a socket or a log, would find the other run's (choice
/// 3821). So the runs of one program take turns, and those of different programs do not wait.
static RUNNING: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
static RUN_ENDED: std::sync::Condvar = std::sync::Condvar::new();

/// A program's turn to run, held until it is dropped.
struct Turn(String);

impl Drop for Turn {
    fn drop(&mut self) {
        let mut running = RUNNING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        running.retain(|name| *name != self.0);
        RUN_ENDED.notify_all();
    }
}

/// Waits until no other run of the program `name` is running, and gives its turn.
fn turn_of(name: &str) -> Turn {
    let mut running = RUNNING.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    while running.iter().any(|other| other == name) {
        running = RUN_ENDED.wait(running).unwrap_or_else(|poisoned| poisoned.into_inner());
    }
    running.push(name.to_string());
    Turn(name.to_string())
}

fn run_file(path: &Path) -> String {
    let src = std::fs::read_to_string(path).unwrap();
    let name = path.file_name().unwrap().to_string_lossy();
    let _turn = turn_of(&name);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let given = given(path, &root.join("target").join("io").join("interpreted"));
    // A signal reaches the whole process, and one no listener is left for ends it: a program
    // that sends signals runs in a process of its own, as compiled code does. So does one that
    // starts other programs, which finds `sg-test-tool` on the `PATH` of its own process. So
    // does one whose tasks panic under a group: the messages are told as the tasks panic, from
    // the file of the program, and a panic as one unwinds ends the process. So does one that
    // locks files (choice 3034): a lock belongs to the open file, and a process the tests start
    // from another thread holds a copy of each open file between its fork and its exec, so a
    // `tryLock` there could find the program's own file locked.
    if name.contains("signals") || name.contains("process") || name.starts_with("panic_task_group_") || name.starts_with("ok_file_lock") {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_sg"));
        if CELLS_ALONE.load(std::sync::atomic::Ordering::Relaxed) {
            command.env("SG_ITEMS", "cells").env("SG_HARDWARE", "none");
        }
        // A program that tests a module inside `std` is written from the folder of those tests
        // (`http/panic_task_group_http_late_limit.sg`), as compiled code writes it.
        let (folder, written) = match in_library(path) {
            true => (library_root(), path.strip_prefix(library_root()).unwrap().to_path_buf()),
            false => (path.parent().unwrap().to_path_buf(), PathBuf::from(&*name)),
        };
        let mut child = default_signals(&mut command)
            .arg(&written)
            .args(&given.args)
            .current_dir(&folder)
            .env("PATH", tool_path())
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let input = given.input.clone();
        let feeding = std::thread::spawn(move || {
            use std::io::Write;
            let _ = stdin.write_all(&input);
        });
        // Killed after `PROGRAM_SECONDS`, as a compiled program is: one that waits for ever fails
        // the test and says so, in place of holding up the run.
        let run = wait_within(child, &name);
        feeding.join().unwrap();
        let text = format!("{}{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr), exit_line(run.status.code()));
        return log_times(&with_slashes(&text.replace(&given.dir.display().to_string(), "{dir}")));
    }
    let mut out = Vec::new();
    let mut err = Vec::new();
    // A program that tests a module inside `std` is read from its folder.
    if in_library(path) {
        let mut sources = sg::load(path, false).unwrap();
        if !name.starts_with("error_") {
            sources.lib_dirs = test_lib_dirs();
        }
        let args = given.args.iter().map(|arg| arg.clone().into_bytes()).collect();
        let world = sg::World { args, input: Box::new(std::io::Cursor::new(given.input)), input_is_terminal: false, input_waits: false, err_colour: false, output_is_terminal: false, err_is_terminal: false, own_streams: false, err: &mut err };
        let result = sg::run_sources_in(&sources, &mut out, world);
        let mut text = String::from_utf8(out).unwrap();
        text.push_str(&String::from_utf8(err).unwrap());
        match result {
            Ok(()) => {}
            Err(sg::Stop::Diag(diag)) => text.push_str(&diag.render_in(&sources)),
            Err(sg::Stop::Errors(found)) => text.push_str(&found.render_in(&sources)),
            Err(sg::Stop::Failed(error)) => text.push_str(&sg::failed_line(&error)),
            Err(sg::Stop::Exit(code)) => text.push_str(&exit_line(Some(code as i32))),
            Err(other) => text.push_str(&format!("{other:?}\n")),
        }
        // On Windows the folder is written with `\` (`D:\a\tests\std\`) and the place of a panic, after
        // `with_slashes`, with `/`: both forms are taken away.
        let within = format!("{}/", library_root().display()).replace('\\', "/");
        let text = with_slashes(&text.replace(&given.dir.display().to_string(), "{dir}")).replace(&within, "");
        return default_compiler(&log_times(&text));
    }
    // A file named `tests_...` is run by the test command.
    let result = match name.starts_with("tests_") {
        true => sg::run_tests(&src, &name, &mut out).map(|_| ()),
        false => {
            let args = given.args.iter().map(|arg| arg.clone().into_bytes()).collect();
            let world = sg::World { args, input: Box::new(std::io::Cursor::new(given.input)), input_is_terminal: false, input_waits: false, err_colour: false, output_is_terminal: false, err_is_terminal: false, own_streams: false, err: &mut err };
            let mut sources = sg::Sources::single(&src, "");
            // A program that tells which folders were looked in is not given those of this
            // machine.
            if !name.starts_with("error_") {
                sources.lib_dirs = test_lib_dirs();
            }
            sg::run_sources_in(&sources, &mut out, world)
        }
    };
    let mut text = String::from_utf8(out).unwrap();
    text.push_str(&String::from_utf8(err).unwrap());
    match result {
        Ok(()) => {}
        Err(sg::Stop::Diag(diag)) => text.push_str(&diag.render(&src, &name)),
        Err(sg::Stop::Errors(found)) => text.push_str(&found.render(&src, &name)),
        Err(sg::Stop::Failed(error)) => text.push_str(&sg::failed_line(&error)),
        Err(sg::Stop::Exit(code)) => text.push_str(&exit_line(Some(code as i32))),
        Err(other) => text.push_str(&format!("{other:?}\n")),
    }
    default_compiler(&log_times(&with_slashes(&text.replace(&given.dir.display().to_string(), "{dir}"))))
}

/// A message that names the C compiler, written with the name of the one used when `CC` names
/// none (`cc`, on Windows `clang`): `CC` is honoured (1533), and the tests of other machines set it.
fn default_compiler(text: &str) -> String {
    let default = if cfg!(windows) { "clang" } else { "cc" };
    text.replace(&format!("the C compiler `{}`", sg::cc::shown_here()), &format!("the C compiler `{default}`"))
}

/// A program of several files: `path` is its main file, or its folder. With `tests` the test
/// command is run on it. The folder the program is in is left out of the paths in the output.
fn run_program(path: &Path, tests: bool, within: &Path) -> String {
    let mut sources = sg::load(path, tests).unwrap();
    sources.lib_dirs = test_lib_dirs();
    let mut out = Vec::new();
    let mut err = Vec::new();
    // What a program writes to its standard error, and the exit code it gives, are kept as
    // for a program of one file, so that compiled code is held to the same.
    let result = match tests {
        true => sg::test_sources(&sources, &mut out, false).map(|_| ()),
        false => {
            let world = sg::World { args: Vec::new(), input: Box::new(std::io::empty()), input_is_terminal: false, input_waits: false, err_colour: false, output_is_terminal: false, err_is_terminal: false, own_streams: false, err: &mut err };
            sg::run_sources_in(&sources, &mut out, world)
        }
    };
    let mut text = String::from_utf8(out).unwrap();
    text.push_str(&String::from_utf8(err).unwrap());
    match result {
        Ok(()) => {}
        Err(sg::Stop::Diag(diag)) => text.push_str(&diag.render_in(&sources)),
        Err(sg::Stop::Errors(found)) => text.push_str(&found.render_in(&sources)),
        Err(sg::Stop::Failed(error)) => text.push_str(&sg::failed_line(&error)),
        Err(sg::Stop::Exit(code)) => text.push_str(&exit_line(Some(code as i32))),
        Err(other) => text.push_str(&format!("{other:?}\n")),
    }
    let text = log_times(&with_slashes(&text));
    under_tests(&text.replace(&format!("{}/", within.display()), "").replace(&format!("{}/", within.display()).replace('\\', "/"), ""))
}

/// What a program printed, with a file of the folder of the tests that is outside the program's
/// own folder named from `tests` on (`packages/lib/places/places.sg:33:16`): a program of
/// `tests/modules` that takes a package of `tests/packages/lib` shows a panic inside a method
/// the runtime calls on its own at the line of the package (choice 3261), and the path of that
/// file would be this machine's otherwise.
fn under_tests(text: &str) -> String {
    let tests = format!("{}/", Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").display());
    text.replace(&tests, "").replace(&tests.replace('\\', "/"), "")
}

/// On Windows the place of an error is written with `\` (`--> stock\items.sg:3:5`); the
/// output of the program is compared with these written as on Linux and macOS.
/// The time at the start of a line of `Log` (`2026-11-19T20:15:03.123Z INFO  `) as `<time> `, so that
/// the output of a program that logs is the same on every run (choice 1453), and the time of a line
/// of JSON (`{"time":"2026-11-19T20:15:03.123Z"`, choice 3974) as `<time>`. Only a time of exactly
/// that form is replaced: one written otherwise shows in the difference.
fn log_times(text: &str) -> String {
    const FORM: &[u8] = b"0000-00-00T00:00:00.000Z ";
    let mut shown = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        let bytes = line.as_bytes();
        let stamped = bytes.len() >= FORM.len()
            && FORM.iter().zip(bytes).all(|(form, byte)| match form {
                b'0' => byte.is_ascii_digit(),
                other => other == byte,
            })
            && ["TRACE ", "DEBUG ", "INFO  ", "WARN  ", "ERROR "].iter().any(|level| line[FORM.len()..].starts_with(level));
        // A line of JSON (choice 3974): `{"time":"...Z"` first.
        const JSON: &[u8] = b"{\"time\":\"";
        let json = bytes.starts_with(JSON)
            && bytes.len() >= JSON.len() + FORM.len()
            && FORM[..FORM.len() - 1].iter().zip(&bytes[JSON.len()..]).all(|(form, byte)| match form {
                b'0' => byte.is_ascii_digit(),
                other => other == byte,
            });
        match (stamped, json) {
            (true, _) => {
                shown.push_str("<time> ");
                shown.push_str(&line[FORM.len()..]);
            }
            (false, true) => {
                shown.push_str("{\"time\":\"<time>");
                shown.push_str(&line[JSON.len() + FORM.len() - 1..]);
            }
            (false, false) => shown.push_str(line),
        }
    }
    shown
}

/// Whether a program printed what it is held to. The two may give a line of `std` other numbers: what is put into a file
/// of `std` moves every line under it, and changes nothing a program does.
fn same_output(actual: &str, expected: &str) -> bool {
    actual == expected || lines_of_std(actual, true) == lines_of_std(expected, false)
}

/// `text` with the number of each line of `std` it shows as `<line>`, where the source bears it out:
/// ```text
///   --> <built-in>/std/http/http2.sg:1937:27
///  1937 |                 tasks.add(http2Stream(share core, share state, stream, share info, seed))
///       |                           ^^^^^^^^^^^
/// ```
/// Of what a program `printed` that is so when the line of this number is the one shown, of what it is held to, which was
/// written when the file was another, when the file has the line anywhere. Any other number stays, and shows in the
/// difference.
fn lines_of_std(text: &str, printed: bool) -> String {
    const PLACE: &str = "  --> <built-in>/std/";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/std");
    let mut lines: Vec<String> = text.split('\n').map(str::to_string).collect();
    for at in 0..lines.len().saturating_sub(2) {
        let Some((file, number, column)) = lines[at].strip_prefix(PLACE).and_then(|place| {
            let (file, place) = place.split_once(':')?;
            let (number, column) = place.split_once(':')?;
            Some((file.to_string(), number.to_string(), column.to_string()))
        }) else {
            continue;
        };
        let (edge, source) = (" ".repeat(number.len() + 2), std::fs::read_to_string(root.join(&file)).unwrap_or_default());
        let (Some(code), Some(marks)) = (lines[at + 1].strip_prefix(&format!(" {number} |")), lines[at + 2].strip_prefix(&edge)) else { continue };
        let is_it = |line: &str| line.trim() == code.trim();
        let borne_out = match printed {
            true => number.parse::<usize>().ok().and_then(|number| source.lines().nth(number.checked_sub(1)?)).is_some_and(is_it),
            false => source.lines().any(is_it),
        };
        if borne_out {
            (lines[at], lines[at + 1], lines[at + 2]) = (format!("{PLACE}{file}:<line>:{column}"), format!(" <line> |{code}"), format!("        {marks}"));
        }
    }
    lines.join("\n")
}

#[test]
fn a_line_of_std_is_held_to_what_stands_there() {
    let source = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/std/time.sg")).unwrap();
    // A line that stands once, so that no other number is right for it.
    let (before, code) = source.lines().enumerate().skip(12).find(|(_, line)| line.len() > 40 && source.matches(line).count() == 1).unwrap();
    let shown = |number: usize, code: &str| {
        let edge = " ".repeat(number.to_string().len() + 2);
        format!("panic: it broke\n  --> a.sg:3:5\n 3 |     broken()\n   |     ^^^^^^\n  in the task started here:\n  --> <built-in>/std/time.sg:{number}:9\n {number} | {code}\n{edge}|         ^^^\nexit code 1\n")
    };
    let printed = shown(before + 1, code);
    for written in [before + 1, before - 4, before + 90, 7, 12345] {
        assert!(same_output(&printed, &shown(written, code)), "lines were put above it since {written}");
    }
    assert!(!same_output(&shown(before + 2, code), &printed), "the program gave the number of another line");
    assert!(!same_output(&shown(before + 2, code), &shown(before + 2, code).replace("a.sg:3", "a.sg:4")), "nor is anything else passed over");
    assert!(!same_output(&printed, &shown(before + 1, "no line of the file")), "another line is expected");
    assert!(!same_output(&printed, &shown(before + 9, code).replace(":9\n", ":8\n")), "the column counts");
    assert!(!same_output(&printed, shown(before + 9, code).trim_end()), "and so does the end");
    // A program's own lines are held to their numbers.
    assert!(!same_output(&printed, &printed.replace(" 3 |", " 4 |").replace("a.sg:3", "a.sg:4")));
}

/// A path in the folder of the test, `{dir}` and what follows it up to a `:`, a space or a `)`,
/// written with `/`: an `IoError` names the path a call was given (choice 2443), which Windows
/// joins with `\`.
fn dir_slashes(line: &str) -> String {
    let (mut out, mut rest) = (String::new(), line);
    while let Some(at) = rest.find("{dir}") {
        out.push_str(&rest[..at + 5]);
        rest = &rest[at + 5..];
        let end = rest.find(|c: char| c == ':' || c == ')' || c.is_whitespace()).unwrap_or(rest.len());
        out.push_str(&rest[..end].replace('\\', "/"));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn with_slashes(text: &str) -> String {
    if !cfg!(windows) {
        return text.to_string();
    }
    let lines = text.split_inclusive('\n').map(|line| match line.trim_start().starts_with("--> ") {
        true => line.replace('\\', "/"),
        false => dir_slashes(line),
    });
    lines.collect()
}

/// What a compiled program left behind when it ended: `None` if it freed everything it took,
/// otherwise the report. `plain` is the program as it is built, `sanitized` the same program
/// built with the address sanitizer.
///
/// The sanitizer looks for leaks when the program ends (`leak_sanitizer`). On macOS the system's
/// `leaks` tool runs the plain program: where the sanitizer does not look, and where it saw a leak,
/// since there it takes for leaks what the libraries of the system keep for a thread (the tables of
/// CoreFoundation, the blocks of libdispatch), which it does not see are held, and the tool does:
/// there a leak is one both saw. A tool that cannot be run is an error, not a pass. Neither runs
/// longer than `PROGRAM_SECONDS`, and the tool is ended with the program it started, which would go
/// on without it.
fn left_behind(plain: &Path, sanitized: &Path, args: &[&str], input: &Path) -> Option<String> {
    let stdin = || std::fs::File::open(input).map_or_else(|_| std::process::Stdio::null(), std::process::Stdio::from);
    let within = |command: &mut std::process::Command, end: fn(&mut std::process::Child)| {
        let child = command.args(args).stdin(stdin()).env("PATH", tool_path()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn()?;
        Ok::<_, std::io::Error>(wait_or_end(child, &format!("{} looked at for leaks", plain.display()), end))
    };
    let by_the_tool = || {
        let mut tool = std::process::Command::new("leaks");
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut tool, 0);
        let run = match within(tool.arg("--atExit").arg("--").arg(plain), |tool| {
            let _ = std::process::Command::new("kill").args(["-9", "--", &format!("-{}", tool.id())]).status();
        }) {
            Ok(run) => run,
            Err(error) => return Some(format!("the `leaks` tool could not be run: {error}")),
        };
        let report = String::from_utf8_lossy(&run.stdout).into_owned();
        // "Process 123: 0 leaks for 0 total leaked bytes."
        match report.lines().find(|line| line.contains(" leaks for ") || line.contains(" leak for ")) {
            Some(line) if line.contains(": 0 leaks for ") => None,
            Some(_) => Some(report.lines().filter(|line| line.contains("leak")).take(12).collect::<Vec<_>>().join("\n")),
            None => Some(format!("`leaks` gave no count:\n{report}{}", String::from_utf8_lossy(&run.stderr))),
        }
    };
    if !leak_sanitizer() {
        return by_the_tool();
    }
    let run = match within(std::process::Command::new(sanitized).env("ASAN_OPTIONS", "detect_leaks=1"), |program| {
        let _ = program.kill();
    }) {
        Ok(run) => run,
        Err(error) => return Some(format!("the sanitized program could not be run: {error}")),
    };
    let report = String::from_utf8_lossy(&run.stderr);
    // Built by a C compiler other than the one `leak_sanitizer` asked.
    if report.contains("detect_leaks is not supported") {
        return Some(format!("the sanitizer of {} does not look for leaks", sanitized.display()));
    }
    let seen = report.contains("LeakSanitizer").then(|| report.lines().skip_while(|line| !line.contains("LeakSanitizer")).take(12).collect::<Vec<_>>().join("\n"))?;
    if !cfg!(target_os = "macos") {
        return Some(seen);
    }
    by_the_tool().map(|told| format!("{told}\nand LeakSanitizer:\n{seen}"))
}

/// A C program that leaks 64 bytes, to try a leak check on.
const LEAKS_ON_PURPOSE: &str = "#include <stdlib.h>\n#include <string.h>\nint main(void) { char* volatile block = malloc(64); memset(block, 1, 64); block = NULL; return 0; }\n";

/// Whether the address sanitizer looks for leaks as the program ends (LeakSanitizer): on Linux,
/// and on macOS where the C compiler of the tests gives it, as LLVM's Clang does and Apple's does
/// not. It takes a tenth of a second for a program the `leaks` tool of macOS takes near three
/// for, and the tool was 42% of the time of `compiled`; on macOS the tool looks again at what it
/// saw (`left_behind`).
fn leak_sanitizer() -> bool {
    if !cfg!(target_os = "macos") {
        return true;
    }
    static GIVEN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *GIVEN.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("leak-sanitizer");
        std::fs::create_dir_all(&dir).unwrap();
        let (c_file, program) = (dir.join(format!("probe-{}.c", std::process::id())), dir.join(format!("probe-{}", std::process::id())));
        std::fs::write(&c_file, LEAKS_ON_PURPOSE).unwrap();
        let built = std::process::Command::new(sg::cc::compiler().unwrap()).args(["-std=c11", "-g", "-fsanitize=address", "-o"]).arg(&program).arg(&c_file).output().unwrap();
        let given = built.status.success() && std::process::Command::new(&program).env("ASAN_OPTIONS", "detect_leaks=1").output().is_ok_and(|run| String::from_utf8_lossy(&run.stderr).contains("LeakSanitizer: detected memory leaks"));
        eprintln!("leaks: looked for by {}", if given { "LeakSanitizer" } else { "the `leaks` tool (the C compiler's address sanitizer does not look for them)" });
        given
    })
}

/// The leak check tried on a C program that leaks on purpose: a check that does not see that
/// leak, or cannot be run, must not let anything pass.
fn leak_check_sees_a_leak(work: &Path) {
    // Each caller builds its own copy, so two tests running at once do not write one file.
    let stem = format!("leaks-on-purpose-{:?}", std::thread::current().id()).replace(['(', ')'], "");
    let (leaky_c, leaky, leaky_san) = (work.join(format!("{stem}.c")), work.join(&stem), work.join(format!("{stem}-san")));
    std::fs::write(&leaky_c, LEAKS_ON_PURPOSE).unwrap();
    for (out, flags) in [(&leaky, &["-O1"][..]), (&leaky_san, &["-O1", "-g", "-fsanitize=address"][..])] {
        let cc = std::process::Command::new(sg::cc::compiler().unwrap()).arg("-std=c11").args(flags).arg("-o").arg(out).arg(&leaky_c).output().unwrap();
        assert!(cc.status.success(), "the C compiler rejected the program that leaks on purpose:\n{}", String::from_utf8_lossy(&cc.stderr));
    }
    let seen = left_behind(&leaky, &leaky_san, &[], Path::new(""));
    assert!(
        seen.as_deref().is_some_and(|report| (report.contains("leak") || report.contains("Leak")) && !report.contains("could not be run")),
        "the leak check does not see a leak that is there, so it cannot be trusted: {seen:?}"
    );
}

/// The thread sanitizer tried on a C program that races on purpose: a check that does not see
/// that race, or cannot be built, must not let the programs on several threads pass.
fn race_check_sees_a_race(work: &Path) {
    let stem = format!("races-on-purpose-{:?}", std::thread::current().id()).replace(['(', ')'], "");
    let (racy_c, racy) = (work.join(format!("{stem}.c")), work.join(&stem));
    std::fs::write(
        &racy_c,
        "#include <pthread.h>\n#include <stdio.h>\nstatic long count = 0;\nstatic void* add(void* p) { (void)p; for (int i = 0; i < 1000; i++) count++; return NULL; }\n\
         int main(void) { pthread_t a, b; pthread_create(&a, NULL, add, NULL); pthread_create(&b, NULL, add, NULL); pthread_join(a, NULL); pthread_join(b, NULL); printf(\"%ld\\n\", count); return 0; }\n",
    )
    .unwrap();
    let cc = std::process::Command::new("cc").args(["-std=c11", "-O1", "-g", "-fsanitize=thread", "-o"]).arg(&racy).arg(&racy_c).arg("-pthread").output().unwrap();
    assert!(cc.status.success(), "the C compiler cannot build a program under the thread sanitizer:\n{}", String::from_utf8_lossy(&cc.stderr));
    let run = std::process::Command::new(&racy).output().unwrap();
    assert!(
        String::from_utf8_lossy(&run.stderr).contains("ThreadSanitizer: data race"),
        "the thread sanitizer does not see a race that is there, so it cannot be trusted:\n{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// Programs with modules. `tests/modules` holds a few modules (folders) and, next to them,
/// programs of one file that use them. A folder with a `main.sg` is a program of its own: it
/// is run as a folder, and so are its tests.
#[test]
fn modules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    // (what is run, with the test command, the expected output, the folder left out of paths)
    let mut runs: Vec<(PathBuf, bool, PathBuf, PathBuf)> = Vec::new();
    let dir = root.join("tests/modules");
    let mut entries: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().path()).collect();
    entries.push(root.join("examples/shop"));
    entries.push(root.join("examples/zlib"));
    entries.push(root.join("examples/sqlite"));
    entries.push(root.join("examples/sql"));
    entries.push(root.join("examples/curl"));
    entries.push(root.join("examples/headers"));
    entries.push(root.join("examples/shutdown"));
    entries.push(root.join("examples/queue"));
    entries.push(root.join("examples/calclib"));
    // The module of `examples/bare` that needs no machine: its tests.
    entries.push(root.join("examples/bare/log"));
    // Programs whose `sg.project` takes packages from `tests/packages/lib` (choice 1552).
    for entry in std::fs::read_dir(root.join("tests/packages")).unwrap() {
        entries.push(entry.unwrap().path());
    }
    entries.sort();
    for path in entries {
        if path.extension().is_some_and(|ext| ext == "sg") {
            runs.push((path.clone(), false, path.with_extension("out"), dir.clone()));
        } else if path.join("main.sg").exists() {
            let within = path.parent().unwrap().to_path_buf();
            runs.push((path.clone(), false, path.join("main.out"), within.clone()));
            runs.push((path.clone(), true, path.join("tests.out"), within));
        } else if path.join("tests.out").exists() {
            // A library has no `main`, only its tests.
            runs.push((path.clone(), true, path.join("tests.out"), path.parent().unwrap().to_path_buf()));
        }
    }
    assert!(runs.len() > 10);

    let failures: Vec<String> = in_parallel(&runs, |(path, tests, golden, within)| {
        let actual = run_program(path, *tests, within);
        if update {
            write_golden(golden, &actual);
            return None;
        }
        let expected = std::fs::read_to_string(golden_of(golden)).unwrap_or_default();
        (!same_output(&actual, &expected)).then(|| format!("--- {}\nexpected:\n{expected}\nactual:\n{actual}", golden.strip_prefix(root).unwrap().display()))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{} program(s) differ:\n{}", failures.len(), failures.join("\n"));
}

/// What a program asks of the C compiler's own library when it is not optimised, as `sg build`
/// compiles a debug build: nothing of 128 bits (`__udivti3` and its kin), which Windows does not
/// link (the C compiler's library is not given to the linker there). Each program of one file is
/// compiled into an object, its undefined names read; on every system, so that what would break
/// Windows is seen where the code is written.
#[test]
fn needs_nothing_of_128_bits() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("unoptimised");
    std::fs::create_dir_all(&work).unwrap();
    let mut files: Vec<PathBuf> = Vec::new();
    for dir in ["examples", "tests/cases", "tests/release", "bench"] {
        for entry in std::fs::read_dir(root.join(dir)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "sg") {
                files.push(path);
            }
        }
    }
    files.sort();
    let nm = match cfg!(windows) {
        true => sg::cc::compiler().ok().and_then(|cc| Path::new(&cc).parent().map(|dir| dir.join("llvm-nm.exe"))).filter(|path| path.exists()).map_or_else(|| "llvm-nm".into(), PathBuf::into_os_string),
        false => std::ffi::OsString::from("nm"),
    };
    // For each program: whether it was built, and what it asks for that it should not.
    let done = in_parallel(&files, |path| {
        let mut failures = Vec::new();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let release = path.parent().is_some_and(|dir| dir.ends_with("release"));
        let Ok(code) = sg::emit_c(&std::fs::read_to_string(path).unwrap(), &name, !release) else { return (false, failures) };
        let stem = format!("{}-{}", path.parent().unwrap().file_name().unwrap().to_string_lossy(), path.file_stem().unwrap().to_string_lossy());
        let (c_file, object) = (work.join(format!("{stem}.c")), work.join(format!("{stem}.o")));
        std::fs::write(&c_file, code).unwrap();
        let made = c_command().args(["-std=c11", "-O0", "-w", "-c", "-o"]).arg(&object).args(c_input(&c_file)).output().unwrap();
        if !made.status.success() {
            failures.push(format!("{name}: {}", String::from_utf8_lossy(&made.stderr)));
            return (false, failures);
        }
        let listed = std::process::Command::new(&nm).arg("-u").arg(&object).output().unwrap();
        assert!(listed.status.success(), "nm: {}", String::from_utf8_lossy(&listed.stderr));
        for line in String::from_utf8_lossy(&listed.stdout).lines() {
            let wanted = line.split_whitespace().last().unwrap_or_default();
            if ["ti3", "ti4", "mulodi4"].iter().any(|end| wanted.ends_with(end)) {
                failures.push(format!("{name} asks the C compiler's library for `{wanted}`"));
            }
        }
        if failures.is_empty() {
            remove_built(&[c_file, object]);
        }
        (true, failures)
    });
    let built = done.iter().filter(|(built, _)| *built).count();
    let failures: Vec<String> = done.into_iter().flat_map(|(_, failures)| failures).collect();
    assert!(built > 250, "only {built} programs were compiled");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// What the process holds of the machine's memory, in KB, as Linux says it under `name` in
/// `/proc/self/status`: `VmRSS:` is what it holds now, `VmHWM:` the most it has held.
#[cfg(target_os = "linux")]
fn memory_kb(name: &str) -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    status.lines().find_map(|line| line.strip_prefix(name)).and_then(|rest| rest.trim().trim_end_matches("kB").trim().parse().ok()).unwrap_or(0)
}

/// A program that leaves the process holding this much more memory than before it has what it
/// let go given back to the system (see `run_giving_back`).
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const GIVEN_BACK_KB: u64 = 64 << 10;

/// Gives back to the system the memory the programs interpreted in this process have let go.
/// glibc, the C library of most of Linux, keeps what a thread frees in the part of the heap the
/// thread took it from (an arena, of which a machine of 8 threads has up to 64), and gives the
/// system back only what lies at the end of a part. What a program that held 1 GB let go so
/// stays with the process, while the programs after it take theirs from other parts.
/// `malloc_trim` gives back every page no block lies in.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn give_back() {
    extern "C" {
        fn malloc_trim(pad: usize) -> i32;
    }
    // SAFETY: `malloc_trim` takes the lock of each arena, as `free` does, and changes no block
    // that is in use.
    unsafe { malloc_trim(0) };
}

/// Keeps glibc at the two sizes it starts with: from 128 KB on a block is taken from the system
/// on its own, and goes back to it when freed, and the end of an arena keeps no more than
/// 128 KB free. Left alone, glibc raises the first to the size of each larger block that is
/// freed, up to 32 MB, and the second to twice that; `malloc_trim` leaves the end of an arena as
/// it is, so each arena could then keep 64 MB that nothing gives back.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
fn keep_heap_sizes() {
    extern "C" {
        fn mallopt(parameter: i32, value: i32) -> i32;
    }
    const M_TRIM_THRESHOLD: i32 = -1;
    const M_MMAP_THRESHOLD: i32 = -3;
    static ONCE: std::sync::Once = std::sync::Once::new();
    // SAFETY: `mallopt` writes two numbers of the allocator under the lock of the first arena.
    // The other threads read them as whole words, as they do when glibc itself raises them in
    // `free`, without a lock.
    ONCE.call_once(|| unsafe {
        mallopt(M_TRIM_THRESHOLD, 128 << 10);
        mallopt(M_MMAP_THRESHOLD, 128 << 10);
    });
}

/// `run_file`, and after it the memory the program let go given back to the system when the
/// process is left holding `GIVEN_BACK_KB` more than before (see `give_back`). The programs of
/// `golden` run in this process, several at a time, and a few hold 1 GB or more: measured on
/// Linux with 8 threads, the test held 5.0 GB at most without this and 1.8 GB with it, and took
/// no longer (196 seconds, of which the 175 calls of `malloc_trim` took 2.3 together).
fn run_giving_back(path: &Path) -> String {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        keep_heap_sizes();
        let before = memory_kb("VmRSS:");
        let text = run_file(path);
        if memory_kb("VmRSS:") >= before + GIVEN_BACK_KB {
            give_back();
        }
        text
    }
    #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
    run_file(path)
}

/// The file `GOLDEN_MEMORY` names, for `golden` to tell which of its programs hold much memory,
/// as when the system ends the test for the memory it takes: the programs then run one at a
/// time, and for each a line says how many MB more than before it the process held at most
/// while it ran, with numbers kept as their bytes and with a cell for each item.
/// `GOLDEN_MEMORY=/tmp/memory.tsv cargo test --release --test golden -- --exact golden` and
/// `sort -n /tmp/memory.tsv` put the largest last. Told on Linux, which keeps the most a process
/// has held and starts the count again when asked. A program the test starts as a process of
/// its own (see `run_file`) holds its memory there, and its line says nothing of it.
fn memory_file() -> Option<std::fs::File> {
    let file = std::env::var_os("GOLDEN_MEMORY")?;
    if !cfg!(target_os = "linux") {
        panic!("GOLDEN_MEMORY: the memory of each program is told on Linux alone");
    }
    Some(std::fs::File::create(file).unwrap())
}

/// `work`, a program run alone, and in `told` the line of `memory_file` for it.
#[cfg(target_os = "linux")]
fn measured<R>(told: &mut std::fs::File, cells: bool, path: &Path, work: impl FnOnce() -> R) -> R {
    use std::io::Write;
    #[cfg(target_env = "gnu")]
    give_back();
    // `5` starts the count of the most the process has held again (proc(5), `clear_refs`).
    std::fs::write("/proc/self/clear_refs", "5").unwrap();
    let before = memory_kb("VmRSS:");
    let done = work();
    let most = memory_kb("VmHWM:").saturating_sub(before) >> 10;
    writeln!(told, "{most}\t{}\t{}", if cells { "cells" } else { "bytes" }, path.display()).unwrap();
    done
}

#[cfg(not(target_os = "linux"))]
fn measured<R>(_: &mut std::fs::File, _: bool, _: &Path, work: impl FnOnce() -> R) -> R {
    work()
}

#[test]
fn golden() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    let mut files: Vec<PathBuf> = Vec::new();
    for dir in ["examples", "tests/cases"] {
        for entry in std::fs::read_dir(root.join(dir)).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|ext| ext == "sg") {
                files.push(path);
            }
        }
    }
    files.sort();
    files.extend(library_cases());
    let files = this_shard(longest_first(files));
    assert!(!files.is_empty());
    let mut memory = memory_file();

    // Each program runs with numbers, truths and characters kept as their bytes, and again
    // with a cell for each item: the two give the same answers (choice 2662). The second time,
    // the processor's AES instructions are left unused too, so that `std`'s own AES-GCM is run
    // on a processor that has them (choice 3333), and so is the interpreter's own SHA-256 and
    // SHA-512, so that the rounds of `std` are run interpreted (choice 4431). A program that
    // differs one way does not keep the other way from running: what differs is told of both,
    // at the end.
    let mut differ = Vec::new();
    for cells in [false, true] {
        if cells && update {
            break;
        }
        CELLS_ALONE.store(cells, std::sync::atomic::Ordering::Relaxed);
        sg::interp::keep_items_as_bytes(!cells);
        sg::hardware_aes::use_hardware(!cells);
        let check = |path: &PathBuf| {
            let actual = run_giving_back(path);
            let golden = path.with_extension("out");
            if update {
                write_golden(&golden, &actual);
                return None;
            }
            let expected = std::fs::read_to_string(golden_of(&golden)).unwrap_or_default();
            (!same_output(&actual, &expected)).then(|| format!("--- {}\nexpected:\n{expected}\nactual:\n{actual}", path.strip_prefix(root).unwrap_or(path).display()))
        };
        let checked = match &mut memory {
            Some(told) => files.iter().map(|path| measured(told, cells, path.strip_prefix(root).unwrap_or(path), || check(path))).collect(),
            None => in_parallel(&files, check),
        };
        let failures: Vec<String> = checked.into_iter().flatten().collect();
        sg::interp::keep_items_as_bytes(true);
        sg::hardware_aes::use_hardware(true);
        CELLS_ALONE.store(false, std::sync::atomic::Ordering::Relaxed);
        let kept = if cells { "a cell for each item" } else { "numbers kept as their bytes" };
        if !failures.is_empty() {
            differ.push(format!("{} file(s) differ, with {kept}:\n{}", failures.len(), failures.join("\n")));
        }
    }
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}

/// The programs here that the checker takes and the back end gives no C for, each with why: the
/// interpreter alone runs them. Short, and written, so that a program cannot stop being compiled
/// unseen: one the back end refuses that is not here fails the test, and so does one that is here
/// and is compiled.
const NOT_COMPILED: &[(&str, &str)] = &[("panic_array_no_memory.sg", "an array too big for the memory: no stack holds it, and `sg build` says so (choice 1346)")];

/// What the back end says of an `extern` block none of whose libraries this machine has.
const NO_LIBRARY: &str = "none of the libraries this `extern` block names was found";

/// What became of a program the back end gave no C for (`told` is what it said): nothing to tell
/// when the checker refuses it too (its `.out` is that error), `true` when it is written in
/// `NOT_COMPILED`, and else what the test fails with. A program that calls a library this
/// machine does not have (zlib and curl on Windows) is not the back end's to compile here: it is
/// passed over, and named.
fn not_compiled(name: &str, sources: &sg::Sources, tests: bool, told: &sg::diag::Diags) -> Result<bool, String> {
    if !sg::is_checked(sources, tests) {
        return Ok(false);
    }
    if told.first().msg.starts_with(NO_LIBRARY) {
        eprintln!("{name}: not compiled on this machine: {}", told.first().msg);
        return Ok(false);
    }
    if NOT_COMPILED.iter().any(|(known, _)| *known == name) {
        return Ok(true);
    }
    Err(format!("--- {name}: the checker takes it and the back end gives no C for it, and it is not in `NOT_COMPILED`\n{}", told.first().msg))
}

/// A program that calls a library no machine has is given no C, and the test of compiled programs
/// passes it over as it does the programs of zlib and curl where those are not installed, where
/// one given no C for another reason, and not written in `NOT_COMPILED`, fails it.
#[test]
fn a_library_this_machine_lacks_is_passed_over() {
    let name = "error_extern_none_found.sg";
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases").join(name)).unwrap();
    let sources = sg::Sources::single(&text, name);
    let told = sg::emit_c_sources(&sources, true).expect_err("no machine has the libraries it names");
    assert!(told.first().msg.starts_with(NO_LIBRARY), "{}", told.first().msg);
    assert_eq!(not_compiled(name, &sources, false, &told), Ok(false));
    let other = sg::Sources::single(&std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/panic_array_no_memory.sg")).unwrap(), "other.sg");
    let told = sg::emit_c_sources(&other, true).expect_err("an array no stack holds");
    assert!(not_compiled("other.sg", &other, false, &told).is_err());
}

/// What a program that was compiled fails with when it is written in `NOT_COMPILED`.
fn compiled_after_all(name: &str) -> Option<String> {
    let (_, why) = NOT_COMPILED.iter().find(|(known, _)| *known == name)?;
    Some(format!("--- {name}: it is compiled now, and `NOT_COMPILED` says it is not ({why}): take it out of the list"))
}

/// The back end: every program it can compile must print what the interpreter prints, and
/// panic with the same message (a debug build). The programs in `tests/release` are built as
/// release builds and compared with their own `.out` files: there overflow wraps. A program the
/// checker refuses is passed over; one the back end gives no C for is passed over only if it is
/// written in `NOT_COMPILED`, and is named when the test ends.
///
/// Every compiled program is then run once more to see that it freed everything it took: a
/// value left behind on an early way out is read by nothing and freed by nothing, so neither
/// the output nor the sanitizers show it. Before that the leak check is tried on a C program
/// that leaks on purpose; if it does not see that leak, the test fails instead of passing
/// with a check that checks nothing.
#[test]
fn compiled() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled");
    std::fs::create_dir_all(&work).unwrap();
    let mut files: Vec<PathBuf> = Vec::new();
    for dir in ["examples", "tests/cases", "tests/release"] {
        let Ok(entries) = std::fs::read_dir(root.join(dir)) else { continue };
        for entry in entries {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name.ends_with(".sg") && !name.starts_with("tests_") {
                files.push(path);
            }
        }
    }
    files.sort();
    // The programs that test the modules inside `std`.
    files.extend(library_cases().into_iter().filter(|path| !path.file_name().unwrap().to_string_lossy().starts_with("tests_")));
    // Programs with modules: the programs of one file next to the modules, and the folders
    // that are programs.
    let modules = root.join("tests/modules");
    let mut programs: Vec<PathBuf> = std::fs::read_dir(&modules).unwrap().map(|entry| entry.unwrap().path()).collect();
    programs.push(root.join("examples/shop"));
    programs.push(root.join("examples/zlib"));
    programs.push(root.join("examples/sqlite"));
    programs.push(root.join("examples/sql"));
    programs.push(root.join("examples/curl"));
    programs.push(root.join("examples/headers"));
    programs.push(root.join("examples/shutdown"));
    programs.push(root.join("examples/queue"));
    programs.sort();
    programs.retain(|path| path.extension().is_some_and(|ext| ext == "sg") || path.join("main.sg").exists());
    files.extend(programs);
    let everything: Vec<std::ffi::OsString> = files.iter().filter_map(|path| path.file_name().map(std::ffi::OsStr::to_os_string)).collect();
    let files = this_shard(longest_first(files));
    let total = files.len();

    // `SG_NO_SANITIZERS=1` skips the second, slower build of every program.
    let sanitizers = std::env::var_os("SG_NO_SANITIZERS").is_none();
    // What became of one program.
    #[derive(Default)]
    struct Done {
        failures: Vec<String>,
        compiled: bool,
        sanitized: bool,
        raced: bool,
        // On several threads, and ran without the thread sanitizer, which Windows has not.
        unraced: bool,
        ended_in_panic: bool,
        ended_by_signal: bool,
        leak_free_counted: bool,
        // To be looked at for leaks: the name, the program, the program under the sanitizers,
        // its command line and the file of its input.
        to_look_at: Option<(String, PathBuf, PathBuf, Vec<String>, PathBuf)>,
        // The back end gave no C for it, as `NOT_COMPILED` says.
        not_compiled: Option<String>,
        // What it was built into, taken away once it has passed.
        built_into: Vec<PathBuf>,
        // Where it is recorded once it has passed, and the key it passed with (`key_of`).
        record: Option<(PathBuf, String)>,
        // It passed before as it is now, and was not built or run again (choice 3759).
        passed_over: bool,
        // It passed so, and left no memory behind then.
        leak_free_before: bool,
    }
    impl Done {
        /// What became of a program that passed, as its record keeps it after its key.
        fn outcome(&self) -> String {
            let had = [
                ("compiled", self.compiled),
                ("sanitized", self.sanitized),
                ("raced", self.raced),
                ("unraced", self.unraced),
                ("ended_in_panic", self.ended_in_panic),
                ("ended_by_signal", self.ended_by_signal),
                ("leak_free_counted", self.leak_free_counted),
                ("leak_free", self.to_look_at.is_some()),
            ];
            had.iter().filter(|(_, was)| *was).map(|(name, _)| *name).collect::<Vec<_>>().join(" ")
        }

        /// What became of a program that passed before with this key, as its record says.
        fn passed_before(record: &str, key: &str) -> Option<Done> {
            let (was, outcome) = record.split_once('\n')?;
            if was != key {
                return None;
            }
            let had = |name: &str| outcome.split_whitespace().any(|word| word == name);
            Some(Done {
                compiled: had("compiled"),
                sanitized: had("sanitized"),
                raced: had("raced"),
                unraced: had("unraced"),
                ended_in_panic: had("ended_in_panic"),
                ended_by_signal: had("ended_by_signal"),
                leak_free_counted: had("leak_free_counted"),
                leak_free_before: had("leak_free"),
                passed_over: true,
                ..Done::default()
            })
        }
    }
    let passing_over = passes_over();
    std::fs::create_dir_all(work.join("passed")).unwrap();
    // The thread sanitizer has to see a race that is there before it is trusted.
    if sanitizers && !cfg!(windows) {
        race_check_sees_a_race(&work);
    }
    // Each program is built and run in a folder of its own, several at a time.
    let done = in_parallel(&files, |path| {
        let mut done = Done::default();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        // Deep recursion: both say so when their stack of 1 GB is full, the interpreter naming
        // the call and its line, compiled code neither (choices 1815, 1821 and 1823, tested in
        // `cli.rs`). (An array too big for the memory, of `panic_array_no_memory`, is refused by
        // `sg build`: no stack holds it, choice 1346.)
        if name == "panic_stack_overflow.sg" {
            return done;
        }
        // The interpreter checks every read and write of raw memory against the blocks of
        // `Memory.allocate`; compiled code checks nothing there (it is written inside `unsafe`),
        // and leaves it to the sanitizers.
        if name.starts_with("panic_unsafe_") {
            return done;
        }
        // A library that is not there: the interpreter says so before the program runs, and the
        // C compiler would refuse to link it; where a block names several and none is there, the
        // back end says so itself.
        if name == "error_extern_no_library.sg" || name == "error_extern_none_found.sg" {
            return done;
        }
        // In `tests/release` the build is a release build: overflow wraps.
        let release = path.parent().is_some_and(|dir| dir.ends_with("release"));
        // A program with modules is read from its folder; the folder it is in is left out of
        // the paths in its panic messages, as in the `modules` test.
        let with_modules = path.is_dir() || path.starts_with(&modules) || in_library(path);
        let (mut sources, golden, within) = match with_modules {
            true => {
                let golden = if path.is_dir() { path.join("main.out") } else { path.with_extension("out") };
                let within = if in_library(path) { library_root() } else { path.parent().unwrap().to_path_buf() };
                (sg::load(path, false).unwrap(), golden, format!("{}/", within.display()))
            }
            false => (sg::Sources::single(&std::fs::read_to_string(path).unwrap(), &name), path.with_extension("out"), String::new()),
        };
        sources.static_program = statically();
        // A program the checker rejects, or one of `NOT_COMPILED`.
        let code = match sg::emit_c_sources(&sources, with_modules || !release) {
            Ok(code) => code,
            Err(told) => {
                match not_compiled(&name, &sources, false, &told) {
                    Ok(known) => done.not_compiled = known.then(|| name.clone()),
                    Err(failure) => done.failures.push(failure),
                }
                return done;
            }
        };
        done.failures.extend(compiled_after_all(&name));
        if not_static(&name, &sources, &code, false) {
            return done;
        }
        let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
        let stem = if in_library(path) { format!("package-{stem}") } else if with_modules { format!("modules-{stem}") } else { stem };
        let (c_file, binary) = (work.join(format!("{stem}.c")), program_at(&work, &stem));
        // A program with tasks or `locked` values runs on several threads, and so does one that
        // listens for signals (their relay is a thread).
        let threads = code.contains("#define SG_THREADS 1") || code.contains("#define SG_SIGNALS_ASYNC");
        std::fs::write(&c_file, &code).unwrap();
        let mut cc = c_command();
        cc.args(["-std=c11", "-O1", "-ffp-contract=off"]).args(BLOCK_SITES_BY_FRAMES).args(warnings(&stem)).arg("-o").arg(&binary).args(c_input(&c_file)).args(libraries_of(&code, &binary)).args(system_libs(&work));
        let cc = ready(cc, &code);
        // The same C again under the address and undefined-behaviour sanitizers (below). A large C
        // is not optimized (see `address_level`).
        let checked_binary = program_at(&work, &format!("{stem}-san"));
        let checked_cc = sanitizers.then(|| {
            let mut cc = c_command();
            cc.args(["-std=c11", address_level(&code), SANITIZED_DEBUG, "-ffp-contract=off"]).args(sanitizer_flags(&work)).arg("-o").arg(&checked_binary).args(c_input(&c_file)).args(libraries_of(&code, &checked_binary)).args(system_libs(&work));
            ready(cc, &code)
        });
        // A program on several threads once more under the thread sanitizer, not optimized (see
        // `address_level`), where the machine has it (below).
        let raced_binary = program_at(&work, &format!("{stem}-tsan"));
        let raced_cc = (sanitizers && threads && !cfg!(windows)).then(|| {
            let mut cc = c_command();
            cc.args(["-std=c11", "-O0", "-g", "-ffp-contract=off", "-fsanitize=thread", BLOCK_SITES, "-o"]).arg(&raced_binary).args(c_input(&c_file)).args(libraries_of(&code, &raced_binary)).arg("-lm").arg("-pthread");
            ready(cc, &code)
        });
        done.built_into = vec![c_file.clone(), binary.clone(), checked_binary.clone(), raced_binary.clone()];
        let given = given(path, &work.join("io").join(&stem));
        // A program that passed before as it is now is passed over (choice 3759); one that passes
        // now is recorded so, once its leaks too have been looked at (below).
        if passing_over {
            let commands: Vec<&std::process::Command> = std::iter::once(&cc).chain(checked_cc.as_ref()).chain(raced_cc.as_ref()).collect();
            let key = key_of(&code, &commands, &std::fs::read_to_string(golden_of(&golden)).unwrap_or_default(), path.with_extension("unordered").exists(), &given);
            let record = work.join("passed").join(&stem);
            if let Some(before) = std::fs::read_to_string(&record).ok().and_then(|text| Done::passed_before(&text, &key)) {
                remove_built(&done.built_into);
                return before;
            }
            done.record = Some((record, key));
        }
        let cc = match held_to_the_warnings(&cc, &c_file, &name).and_then(|()| in_units(&cc, &c_file, &code, &name, true)) {
            Ok(cc) => cc,
            Err(failure) => {
                done.failures.push(failure);
                return done;
            }
        };
        if !cc.status.success() {
            done.failures.push(format!("--- {name}: the C compiler rejected it\n{}", String::from_utf8_lossy(&cc.stderr)));
            return done;
        }
        // Each run starts with an empty folder, so a file one run made is not there for the next.
        let run_way = |binary: &Path, rings: bool| {
            let _turn = turn_of(&name);
            let _ = std::fs::remove_dir_all(&given.dir);
            std::fs::create_dir_all(&given.dir).unwrap();
            // Leaks are looked at on their own below (an address sanitizer that looks for them,
            // see `leak_sanitizer`, would look at the end of every run and add its report to the
            // output).
            let mut child = default_signals(&mut std::process::Command::new(binary))
                .args(&given.args)
                // An async function holds on the stack what it needs only between two waits (choice 4641): nothing may
                // look there once it has returned to wait.
                .env("ASAN_OPTIONS", "detect_leaks=0:detect_stack_use_after_return=1")
                .env("PATH", tool_path())
                .envs((!rings).then_some(("SG_IO_URING", "off")))
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            let mut stdin = child.stdin.take().unwrap();
            let input = given.input.clone();
            let feeding = std::thread::spawn(move || {
                use std::io::Write;
                let _ = stdin.write_all(&input);
            });
            let run = wait_within(child, &binary.display().to_string());
            feeding.join().unwrap();
            run
        };
        let run_given = |binary: &Path| run_way(binary, true);
        let run = run_given(&binary);
        let shown = |run: &std::process::Output| {
            let text = format!("{}{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr), exit_line(run.status.code()));
            let text = text.replace(&given.dir.display().to_string(), "{dir}");
            let text = log_times(&with_slashes(&text));
            under_tests(&if within.is_empty() { text } else { text.replace(&within, "").replace(&within.replace('\\', "/"), "") })
        };
        let actual = shown(&run);
        if release && std::env::var_os("UPDATE_GOLDEN").is_some() {
            write_golden(&golden, &actual);
        }
        let expected = std::fs::read_to_string(golden_of(&golden)).unwrap_or_default();
        // Tasks that print in compiled code do so in an order of their own: where the program
        // says so in its `.unordered` file, the lines are compared in any order.
        let unordered = path.with_extension("unordered").exists();
        let same = |actual: &str| match unordered {
            true => {
                let lines = |text: String| {
                    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
                    lines.sort();
                    lines
                };
                lines(lines_of_std(actual, true)) == lines(lines_of_std(&expected, false))
            }
            false => same_output(actual, &expected),
        };
        if !same(&actual) {
            done.failures.push(format!("--- {name}\nexpected:\n{expected}\nactual:\n{actual}"));
        }
        // On Linux a program with loops of the network ran on the rings of io_uring, where the system gives
        // them: once more on those of epoll, which it has everywhere else (choice 4419).
        let on_epoll = |binary: &Path, under: &str| {
            let actual = (cfg!(target_os = "linux") && code.contains("sg_uring_open")).then(|| shown(&run_way(binary, false)))?;
            (!same(&actual)).then(|| format!("--- {name}, on epoll{under}\nexpected:\n{expected}\nactual:\n{actual}"))
        };
        done.failures.extend(on_epoll(&binary, ""));
        done.compiled = true;

        // The same C again under the address and undefined-behaviour sanitizers: a use after
        // free, a double free or a read outside a buffer would stop the program here.
        if let Some(mut cc) = checked_cc {
            let cc = cc.output().unwrap();
            if cc.status.success() {
                let run = run_given(&checked_binary);
                let actual = shown(&run);
                if !same(&actual) {
                    done.failures.push(format!("--- {name}, under the sanitizers\nexpected:\n{expected}\nactual:\n{actual}"));
                }
                done.sanitized = true;
                // A panic does not unwind (the row "Copy and cleanup"): what the program owned
                // is given back by the system, not freed, so it is not looked at for leaks.
                // Whether a pointer to it is still in a register when the process ends is up to
                // the C compiler, and a leak tool would judge that.
                // One that a signal ended did not end at all, as far as its memory goes.
                // A panic that ended a task of a group alone unwound it, and the program went on
                // to its end, so what it owned is looked at as any other's (choice 2619).
                let unwound = ["panic_task_group_alone", "panic_task_group_checked_lent", "panic_task_group_interface", "panic_task_group_lambda", "panic_task_group_sort", "panic_task_group_unset_disposable", "panic_task_group_kept_then_taken", "panic_task_group_dispose_async", "panic_task_group_log_output", "panic_task_group_leave_awaits_tasks", "panic_task_group_sql_pool", "panic_task_group_dispose_starts"].iter().any(|alone| name.starts_with(alone));
                if String::from_utf8_lossy(&run.stderr).lines().any(|line| line.starts_with("panic: ")) && !unwound {
                    done.ended_in_panic = true;
                } else if run.status.code().is_none() {
                    done.ended_by_signal = true;
                } else if cfg!(windows) {
                    // No LeakSanitizer on Windows: the count of blocks of the debug build looked
                    // (`leak:` in the output, compared above).
                    done.leak_free_counted = true;
                } else {
                    done.to_look_at = Some((name.clone(), binary.clone(), checked_binary, given.args.clone(), path.with_extension("in")));
                }
            } else {
                done.failures.push(format!("--- {name}: the C compiler rejected it under the sanitizers\n{}", String::from_utf8_lossy(&cc.stderr)));
            }
        }

        // A program on several threads once more under the thread sanitizer, not optimized (see
        // `address_level`): two threads that reach the same memory without a lock between them
        // would stop it here. Windows has no thread sanitizer: what was not checked there is
        // counted, and said below.
        if sanitizers && threads && cfg!(windows) {
            done.unraced = true;
        } else if let Some(mut cc) = raced_cc {
            let cc = cc.output().unwrap();
            if cc.status.success() {
                let run = run_given(&raced_binary);
                let actual = shown(&run);
                if !same(&actual) {
                    done.failures.push(format!("--- {name}, under the thread sanitizer\nexpected:\n{expected}\nactual:\n{actual}"));
                }
                done.failures.extend(on_epoll(&raced_binary, " under the thread sanitizer"));
                done.raced = true;
            } else {
                done.failures.push(format!("--- {name}: the C compiler rejected it under the thread sanitizer\n{}", String::from_utf8_lossy(&cc.stderr)));
            }
        }
        if done.failures.is_empty() && done.to_look_at.is_none() {
            remove_built(&done.built_into);
        }
        done
    });
    let mut failures = Vec::new();
    let (mut compiled, mut sanitized, mut raced, mut unraced) = (0, 0, 0, 0);
    let (mut ended_in_panic, mut ended_by_signal, mut leak_free_counted) = (0, 0, 0);
    let (mut built, mut not_compiled) = (Vec::new(), Vec::new());
    let (mut passed_over, mut leak_free_before) = (0, 0);
    // The records of the programs that passed now: the name of one whose leaks are still to be
    // looked at, where it is recorded, and what.
    let mut passed: Vec<(Option<String>, PathBuf, String)> = Vec::new();
    // What the programs whose leaks are still to be looked at were built into, by their names.
    let mut built_into: Vec<(String, Vec<PathBuf>)> = Vec::new();
    for mut done in done {
        if let (true, Some((name, ..))) = (done.failures.is_empty(), &done.to_look_at) {
            built_into.push((name.clone(), std::mem::take(&mut done.built_into)));
        }
        if let (true, Some((record, key))) = (done.failures.is_empty(), &done.record) {
            passed.push((done.to_look_at.as_ref().map(|(name, ..)| name.clone()), record.clone(), format!("{key}\n{}\n", done.outcome())));
        }
        passed_over += usize::from(done.passed_over);
        leak_free_before += usize::from(done.leak_free_before);
        failures.extend(done.failures);
        not_compiled.extend(done.not_compiled);
        compiled += usize::from(done.compiled);
        sanitized += usize::from(done.sanitized);
        raced += usize::from(done.raced);
        unraced += usize::from(done.unraced);
        ended_in_panic += usize::from(done.ended_in_panic);
        ended_by_signal += usize::from(done.ended_by_signal);
        leak_free_counted += usize::from(done.leak_free_counted);
        built.extend(done.to_look_at);
    }

    // Leaks. First the check itself: it has to see a leak that is there.
    let mut leak_free = leak_free_counted + leak_free_before;
    let mut leaked: Vec<String> = Vec::new();
    if sanitizers && cfg!(windows) {
        eprintln!("leaks: looked at by the count of blocks of each debug build (LeakSanitizer is not on Windows)");
        eprintln!("thread sanitizer: not on Windows; {unraced} program(s) on several threads ran without it");
    }
    if sanitizers && !cfg!(windows) {
        leak_check_sees_a_leak(&work);

        // Then every program, several at a time.
        let found: Vec<(String, String)> = in_parallel(&built, |(name, plain, checked, args, input)| {
            let args: Vec<&str> = args.iter().map(String::as_str).collect();
            left_behind(plain, checked, &args, input).map(|report| (name.clone(), format!("--- {name}: memory was left behind\n{report}")))
        })
        .into_iter()
        .flatten()
        .collect();
        leak_free += built.len() - found.len();
        for (name, failure) in found {
            leaked.push(name);
            failures.push(failure);
        }
    } else if !sanitizers {
        eprintln!("SG_NO_SANITIZERS is set: the compiled programs were NOT run under the sanitizers and NOT looked at for leaks");
    }
    for (_, files) in built_into.iter().filter(|(name, _)| !leaked.contains(name)) {
        remove_built(files);
    }
    // What passed is recorded, also when others failed: a run after it builds and runs those.
    for (looked_at, record, outcome) in passed {
        if looked_at.is_none_or(|name| !leaked.contains(&name)) {
            std::fs::write(record, outcome).unwrap();
        }
    }
    if passing_over {
        eprintln!("{passed_over} of the {total} programs passed before as they are now, and were not built or run again (`GOLDEN_ALL=1` runs them; CI runs all)");
    }
    assert!(failures.is_empty(), "{} compiled program(s) differ:\n{}", failures.len(), failures.join("\n"));
    // The list names what is there: a program of it that is gone, or that the checker refuses
    // now, is taken out (the programs of tests are looked at by `compiled_tests`). One of another
    // part of `GOLDEN_SHARD` is looked at there.
    let elsewhere = |known: &str| everything.iter().any(|name| name == known) && !files.iter().any(|path| path.file_name().is_some_and(|name| name == known));
    for (known, _) in NOT_COMPILED.iter().filter(|(known, _)| !known.starts_with("tests_") && !elsewhere(known)) {
        assert!(not_compiled.iter().any(|name| name == known), "`NOT_COMPILED` names {known}, and no program the back end gave no C for has that name");
    }
    assert!(compiled >= 10, "only {compiled} programs were compiled: the back end skips too much");
    assert!(
        !sanitizers || leak_free + ended_in_panic + ended_by_signal == compiled,
        "only {leak_free} of {compiled} compiled programs were looked at for leaks ({ended_in_panic} ended in a panic, {ended_by_signal} by a signal)"
    );
    assert!(!sanitizers || raced > 0 || cfg!(windows), "no program on several threads ran under the thread sanitizer");
    eprintln!("{} program(s) the checker takes were given no C, as `NOT_COMPILED` says: {}", not_compiled.len(), not_compiled.join(", "));
    eprintln!(
        "{compiled} of {total} programs compiled through C and gave the same output; {sanitized} also ran clean under the sanitizers, {raced} on several threads under the thread sanitizer; {leak_free} of those that did not end in a panic or by a signal left no memory behind ({ended_in_panic} ended in a panic, {ended_by_signal} by a signal)"
    );
}

/// Compiled code reads the input the async way on a thread of input and output, so a task that
/// waits for a line holds no thread of the pool (the interpreter holds every task meanwhile, so
/// this is a test of compiled code alone). Sixty-four tasks wait for a line each, more than the
/// pool has threads, and a task that only waits for a delay still runs: its line on the standard
/// error is looked for before any input is given.
#[test]
fn compiled_input_waits_alone() {
    const PROGRAM: &str = r#"
async Result<long, IoError> one() {
    var line = ""
    _ = try await Stdin.readLineAsync(ref line)
    return Ok(line.length())
}

async Result<long, IoError> readers(int depth) {
    if depth == 0 {
        return await one()
    }
    var left = readers(depth - 1)
    var right = readers(depth - 1)
    long sum = try await left
    sum += try await right
    return Ok(sum)
}

async void tick() {
    await Task.delay(20)
    printError("tick")
}

async Result<void, IoError> main() {
    var ticking = tick()
    var lines = readers(6)
    await ticking
    print(try await lines)
    return Ok()
}
"#;
    use std::io::{BufRead, Write};
    let binary = build_compiled(PROGRAM, "input-waits-alone");
    let mut child = std::process::Command::new(&binary)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let errors = child.stderr.take().unwrap();
    let (send, lines) = std::sync::mpsc::channel();
    let reading = std::thread::spawn(move || {
        for line in std::io::BufReader::new(errors).lines() {
            let _ = send.send(line.unwrap());
        }
    });
    let first = lines.recv_timeout(std::time::Duration::from_secs(10));
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all("ab\n".repeat(64).as_bytes()).unwrap();
    drop(stdin);
    let run = child.wait_with_output().unwrap();
    reading.join().unwrap();
    assert_eq!(first.as_deref(), Ok("tick"), "the task that waits for a delay did not run while the others waited for the input");
    assert_eq!(String::from_utf8_lossy(&run.stdout), "128\n");
    assert!(run.status.success());
}

/// A token ends a wait for a line of the input at once, and the line that comes later is not
/// lost: the next read gets it. The input is a pipe that is written only once the cancel has
/// been seen on the standard error, in compiled code and in the interpreter alike.
const INPUT_CANCEL: &str = r#"
async Result<void, IoError> main() {
    var line = ""
    var soon = CancellationSource.after(50)
    match await Stdin.readLineAsync(ref line, soon.token()) {
        Ok(more) => printError($"early: {more} {line}")
        Error(cause) => printError($"first: {cause}")
    }
    var more = try await Stdin.readLineAsync(ref line)
    print($"then: {more} {line}")
    return Ok()
}
"#;

/// Waits for the first line on `errors`, then writes `late\n` into `input` and lets it go.
fn feed_after_cancel(errors: impl std::io::Read + Send + 'static, mut input: impl std::io::Write) -> Result<String, std::sync::mpsc::RecvTimeoutError> {
    use std::io::BufRead;
    let (send, lines) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(errors).lines() {
            let Ok(line) = line else { break };
            let _ = send.send(line);
        }
    });
    let first = lines.recv_timeout(std::time::Duration::from_secs(10));
    let _ = input.write_all(b"late\n");
    first
}

/// `hold` waits once on a shared datagram socket, which puts the socket on the loop of its thread, and then keeps that
/// thread until `hear` has had a second datagram on the same socket.
const LONG_TASK_HOLDS: &str = r#"
struct Flag {
    bool holding
    bool heard
}

bool isHolding(shared locked Flag flag) {
    lock flag as f {
        return f.holding
    }
}

bool isHeard(shared locked Flag flag) {
    lock flag as f {
        return f.heard
    }
}

async Result<nint, IoError> hold(shared UdpSocket socket, shared locked Flag flag) {
    var buffer = byte[64]
    var got = try await socket.receiveFromAsync(ref buffer)
    lock flag as f {
        f.holding = true
    }
    while !isHeard(share flag) {
        Atomic.spinLoop()
    }
    return Ok(got.count)
}

async Result<nint, IoError> hear(shared UdpSocket socket, shared locked Flag flag) {
    var buffer = byte[64]
    var got = try await socket.receiveFromAsync(ref buffer)
    lock flag as f {
        f.heard = true
    }
    return Ok(got.count)
}

async Result<void, IoError> main() {
    var flag = new shared locked Flag { holding = false, heard = false }
    var server = new shared (try UdpSocket.bind("127.0.0.1:0"))
    var to = server.localAddress()
    var client = try UdpSocket.bind("127.0.0.1:0")
    var holder = hold(share server, share flag)
    await Task.delay(10)
    try await client.sendToAsync("one".asBytes(), to)
    while !isHolding(share flag) {
        await Task.delay(1)
    }
    var hearer = hear(share server, share flag)
    await Task.delay(10)
    try await client.sendToAsync("second".asBytes(), to)
    var heard = try await hearer
    var held = try await holder
    print($"heard {heard} bytes while a task held its thread with {held}")
    return Ok()
}
"#;

/// A task that keeps its thread of the pool for long does not hold up the sockets on that thread's
/// loop of the network: the clock's thread looks at a loop nobody has looked at for a while, and
/// another thread runs the task it wakes (choice 1711). In `LONG_TASK_HOLDS`, were nobody to look at that
/// loop, the program would never end. A pool of two threads; compiled code alone, since the interpreter runs every
/// task on one thread.
#[test]
fn compiled_long_task_leaves_its_loop() {
    ends_on_two_threads(LONG_TASK_HOLDS, "long-task-leaves-its-loop", "heard 6 bytes while a task held its thread with 3\n", "the sockets of a thread busy with one task were not looked at");
}

/// Where the tasks are long the threads with nothing to do sleep on all the loops of the network together, and one of
/// them takes what comes for a socket on the loop of a thread that computes (choice 4426). The clock's thread is made to
/// look at no loop here, and to take any task for a long one, so that only the thread asleep can end the program.
/// Linux alone has that sleep.
#[test]
#[cfg(target_os = "linux")]
fn compiled_long_tasks_share_a_sleep() {
    const LOOKS: &str = "if ((rounds == w->watched || gives) && sg_pool_round(w, false) ";
    let c = sg::emit_c(LONG_TASK_HOLDS, "long-tasks-share-a-sleep.sg", true).unwrap();
    assert_eq!(c.matches(LOOKS).count(), 1, "the look of the clock's thread at a loop is not where this test leaves it out");
    let c = format!("{ALWAYS_LONG}{}", c.replace(LOOKS, &LOOKS.replace("((rounds", "(false && (rounds")));
    c_ends_on_two_threads(&c, "long-tasks-share-a-sleep", "heard 6 bytes while a task held its thread with 3\n", "no thread slept on the loop of a thread busy with one task");
}

/// Any task is a long one (`sg_pool_lengths`), from the first the clock's thread sees.
#[cfg(target_os = "linux")]
const ALWAYS_LONG: &str = "#define SG_LONG_TASK 0\n#define SG_LONG_SURE 1\n";

/// What a task asked the ring of io_uring of its thread for (choice 4419) is not held up by the task that
/// thread runs next, however long that takes: the kernel is told of it, and the answer taken, by the clock's
/// thread; and a cancel calls it off at once, told of or not, on whatever thread. `waits` wakes `holds` into the slot of
/// its thread, and then waits for bytes: what it asked for lies in the ring of a thread that runs
/// `holds` until those bytes came, or the cancel that `holds` itself gives took hold. Were it left to that thread, the program would never
/// end. A pool of two threads; on the other systems, and where Linux gives no ring, the same is asked of the
/// loop.
#[test]
fn compiled_long_task_leaves_its_ring() {
    const PROGRAM: &str = r#"
struct Flag {
    atomic bool over
}

async void holds(Channel<int> go, CancellationSource source, bool cancels, shared Flag flag) {
    _ = await go.receiveAsync()
    if cancels {
        source.cancel()
    }
    while !flag.over.load(MemoryOrder.Acquire) {
        Atomic.spinLoop()
    }
}

async Result<string, IoError> waits(TcpStream conn, bool cancels) {
    var source = CancellationSource()
    var token = source.token()
    var flag = new shared Flag { over = atomic false }
    var go = Channel<int>(1)
    var tell = go.sender()
    var held = holds(go, source, cancels, share flag)
    _ = await tell.sendAsync(1)
    var buffer = byte[16](0)
    var got = await conn.readBytesAsync(ref buffer, token)
    flag.over.store(true, MemoryOrder.Release)
    await held
    match got {
        Ok(n) => return Ok($"{n} bytes".toString())
        Error(cause) => return Ok($"{cause}".toString())
    }
}

async Result<void, IoError> main() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var address = $"127.0.0.1:{listener.port()}".toString()
    var came = 0
    var cancelled = 0
    for turn in 0..40 {
        var client = try await TcpStream.connectAsync(address)
        var conn = try await listener.acceptAsync()
        var waiting = waits(conn, turn % 2 == 0)
        if turn % 2 == 1 {
            await Task.delay(2)
            try await client.writeBytesAsync("four".asBytes())
        }
        match try await waiting {
            "4 bytes" => came += 1
            "cancelled" => cancelled += 1
            var other => print(other)
        }
    }
    print($"bytes came {came} times and a cancel {cancelled} times while a task held the thread")
    return Ok()
}
"#;
    ends_on_two_threads(PROGRAM, "long-task-leaves-its-ring", "bytes came 20 times and a cancel 20 times while a task held the thread\n", "what was asked of the ring of a thread busy with one task was not handed over");
}

/// Of many connections that are asked again as soon as they are answered none is left behind (choice 4656): by the time
/// the first had forty answers every other had ten at the least. A round of the loop wakes no more tasks than half the
/// ring of its thread takes. Where it woke all that were ready, a full ring gave its first half to the shared queue, of which
/// a busy thread runs one in every 61 tasks: of these 400 connections 249 were left behind on the rings of io_uring, some
/// without one answer, and 45 on epoll. It runs once more with one task that computes for 20 ms after its tenth answer
/// (choice 4670): the clock's thread then puts what is ready on the loop of that thread on the shared queue, and about 60
/// of the 400 were left behind while a busy thread took one task from there every 61. A pool of one thread, on Linux on
/// both; compiled code alone, since the interpreter has one queue for all its tasks.
#[test]
fn compiled_no_connection_is_left_behind() {
    const PROGRAM: &str = r#"
const int Connections = 400
const int Most = 40

async void answers(TcpStream conn) {
    var buffer = byte[16](0)
    while await conn.readBytesAsync(ref buffer) is Ok(n) && n > 0 {
        if await conn.writeBytesAsync(buffer[..n]) is Error(_) {
            break
        }
    }
}

void computes() {
    var started = Instant.now()
    while started.elapsed() < Duration.fromMilliseconds(20) {
    }
}

// How often it was answered by the time the first had `Most` answers.
async int asks(TcpStream conn, shared atomic bool over, shared atomic bool computed) {
    var buffer = byte[16](0)
    var done = 0
    while !over.load() {
        if await conn.writeBytesAsync("x".asBytes()) is Error(_) || await conn.readBytesAsync(ref buffer) is not Ok(1) {
            break
        }
        done += 1
        if done == 10 && !computed.exchange(true) {
            computes()
        }
        if done == Most {
            over.store(true)
        }
    }
    return done
}

async Result<void, IoError> main(List<string> args) {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var address = $"127.0.0.1:{listener.port()}".toString()
    var clients = List<TcpStream>()
    var answering = List<Task<void>>()
    for _ in 0..Connections {
        clients.add(try await TcpStream.connectAsync(address))
        answering.add(answers(try await listener.acceptAsync()))
    }
    var over = new shared atomic false
    var computed = new shared atomic false
    computed.store(args.isEmpty())
    var asking = List<Task<int>>()
    for conn in clients {
        asking.add(asks(conn, share over, share computed))
    }
    var behind = 0
    for done in await Task.whenAll(asking) {
        behind += done < Most / 4 ? 1 : 0
    }
    await Task.whenAll(answering)
    print($"{behind} of {Connections} connections were left behind")
    return Ok()
}
"#;
    let c = sg::emit_c(PROGRAM, "no-connection-is-left-behind.sg", true).unwrap();
    let binary = compile_c_on_threads(&c, 1, "no-connection-is-left-behind");
    let ways: &[&str] = if cfg!(target_os = "linux") { &["", "off"] } else { &[""] };
    for (way, given) in ways.iter().flat_map(|way| [(way, None), (way, Some("computes"))]) {
        // Two files for each connection, which is more than some systems give a program by themselves.
        let mut command = std::process::Command::new(if cfg!(unix) { "sh".as_ref() } else { binary.as_os_str() });
        if cfg!(unix) {
            command.args(["-c", "ulimit -n 1000 2>/dev/null; exec \"$0\" \"$@\""]).arg(&binary);
        }
        let out = output_within(command.args(given).env("SG_IO_URING", way), "no-connection-is-left-behind");
        let told = String::from_utf8_lossy(&out.stdout);
        assert_eq!(told, "0 of 400 connections were left behind\n", "with SG_IO_URING={way:?}, given {given:?}: {}", String::from_utf8_lossy(&out.stderr));
    }
}

/// Where Linux gives a program io_uring, each thread of the pool has a ring and the program runs on them
/// without a word of its own; `SG_IO_URING=off` gives the loops of epoll, which is also what a program has
/// where the system refuses a ring (choice 4419). Any other value is told in one line and passed over. The
/// rings are counted among the files the program holds, once a connection was read.
#[test]
#[cfg(target_os = "linux")]
fn compiled_rings_or_epoll() {
    unsafe extern "C" {
        fn syscall(number: std::ffi::c_long, ...) -> std::ffi::c_long;
        fn close(fd: std::ffi::c_int) -> std::ffi::c_int;
    }
    const PROGRAM: &str = r#"
async Result<void, IoError> main() {
    var listener = try TcpListener.bind("127.0.0.1:0")
    var client = try await TcpStream.connectAsync($"127.0.0.1:{listener.port()}".toString())
    var conn = try await listener.acceptAsync()
    try await client.writeBytesAsync("four".asBytes())
    var buffer = byte[16](0)
    print($"{try await conn.readBytesAsync(ref buffer)} bytes")
    // Every thread has had a round by now, and opened its ring.
    await Task.delay(50)
    try Stdout.flush()
    var line = ""
    _ = try await Stdin.readLineAsync(ref line)
    return Ok()
}
"#;
    let binary = compile_c_on_threads(&sg::emit_c(PROGRAM, "rings.sg", true).unwrap(), 2, "rings-or-epoll");
    // What the kernel says to this process it says to the program: `io_uring_setup`, which 425 is everywhere.
    let mut params = [0u32; 30];
    let ring = unsafe { syscall(425, 4u32, params.as_mut_ptr()) };
    let given = ring >= 0;
    if given {
        unsafe { close(ring as i32) };
    } else {
        eprintln!("io_uring: this system gives none; only the loops of epoll ran");
    }
    for (value, rings, says) in [(None, 2, ""), (Some("off"), 0, ""), (Some("no"), 2, "SG_IO_URING is set to something other than `off`; it is passed over\n")] {
        let mut run = std::process::Command::new(&binary);
        run.env_remove("SG_IO_URING").stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
        if let Some(value) = value {
            run.env("SG_IO_URING", value);
        }
        let mut child = run.spawn().unwrap();
        // It has read, and waits for its input: its files are there to be counted.
        let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut line = String::new();
        std::io::BufRead::read_line(&mut out, &mut line).unwrap();
        let held = std::fs::read_dir(format!("/proc/{}/fd", child.id())).unwrap().filter(|file| std::fs::read_link(file.as_ref().unwrap().path()).is_ok_and(|to| to.to_string_lossy().contains("io_uring"))).count();
        drop(child.stdin.take());
        let end = child.wait_with_output().unwrap();
        assert!(end.status.success(), "SG_IO_URING={value:?}: {}", String::from_utf8_lossy(&end.stderr));
        assert_eq!((line.as_str(), String::from_utf8_lossy(&end.stderr).as_ref()), ("4 bytes\n", says), "SG_IO_URING={value:?}");
        assert_eq!(held, if given { rings } else { 0 }, "SG_IO_URING={value:?}: the rings the program holds");
    }
}

/// A task that wakes another and then computes does not keep it waiting: the woken task goes in the
/// slot of its thread, which wakes nobody, and the clock's thread, which looks at the slots, wakes
/// another thread to take it (choice 4091). `tells` runs alone on its thread, since the delay left
/// the other thread time to sleep; it wakes `hears` and then keeps its thread until `hears` has run,
/// so the program would never end were nobody to look. A pool of two threads.
#[test]
fn compiled_long_task_leaves_its_slot() {
    const PROGRAM: &str = r#"
struct Flag {
    atomic bool heard
}

async void hears(Channel<int> told, shared Flag flag) {
    int sum = 0
    for _ in 0..20 {
        sum += await told.receiveAsync() ?? 0
        flag.heard.store(true, MemoryOrder.Release)
    }
    print($"heard {sum}")
}

async void tells(Sender<int> tell, shared Flag flag) {
    for i in 0..20 {
        await Task.delay(20)
        flag.heard.store(false, MemoryOrder.Release)
        _ = await tell.sendAsync(i)
        while !flag.heard.load(MemoryOrder.Acquire) {
            Atomic.spinLoop()
        }
    }
}

async void main() {
    var flag = new shared Flag { heard = atomic false }
    var told = Channel<int>(1)
    var tell = told.sender()
    var hearing = hears(told, share flag)
    await tells(tell, share flag)
    await hearing
}
"#;
    ends_on_two_threads(PROGRAM, "long-task-leaves-its-slot", "heard 190\n", "the task that one busy with another had woken was not taken from it");
}

/// A thread of the pool that goes to sleep as a task is put for it sees the task, or whoever put it
/// wakes the thread (choice 4114). In each round `drives` wakes two tasks, of which the first goes on
/// the ring of its thread, and keeps the thread until one of them has run on the other, which goes to
/// sleep at about that moment: the rounds begin after waits of many lengths, most of them short. The
/// clock's thread, which looks at the rings and would hide a wake that is lost for a millisecond or
/// more, does not look here; and no thread rests before it goes to sleep, which would find the task too
/// (choice 4129). With the last look of the thread that goes to sleep left out, the program
/// stopped within a hundred thousand rounds nearly every time. A pool of two threads.
/// It runs once more with 20 microseconds before a thread that did not search goes to sleep, where
/// the other may stop searching and put a task: the program stopped 23 times of 24 while only a thread
/// that had searched looked once more (choice 4118). Each run ends after 5 seconds, however few
/// rounds it had: where to wake a thread takes long, all of them took 19.
#[test]
fn compiled_no_wake_of_the_pool_is_lost() {
    const PROGRAM: &str = r#"async void answers(Channel<long> asked, shared atomic long done, Sender<long> back) {
    while true {
        var i = await asked.receiveAsync()
        if i is null {
            return
        }
        _ = done.fetchAdd(1)
        _ = await back.sendAsync(i)
    }
}

async long drives(long rounds) {
    long zero = 0
    var done = new shared atomic zero
    var back = Channel<long>(4)
    var first = Channel<long>(1)
    var second = Channel<long>(1)
    var toFirst = first.sender()
    var toSecond = second.sender()
    var tasks = TaskGroup()
    tasks.add(answers(first, share done, back.sender()))
    tasks.add(answers(second, share done, back.sender()))
    long random = 1
    long idled = 0
    var start = Instant.now()
    for round in 0..rounds {
        if start.elapsed().nanoseconds() > 5000000000 {
            break
        }
        random = (random * 1103515245 + 12345) % 2147483648
        long most = 1
        for _ in 0..random / 4096 % 13 {
            most *= 2
        }
        long x = 1
        for i in 0..random / 65536 % most {
            x = (x * 31 + i) % 1000003
        }
        idled += x % 2
        long before = done.load()
        _ = await toFirst.sendAsync(round)
        _ = await toSecond.sendAsync(round)
        while done.load() == before {
        }
        for _ in 0..2 {
            _ = await back.receiveAsync()
        }
    }
    toFirst = Channel<long>(1).sender()
    toSecond = Channel<long>(1).sender()
    await tasks.whenAll()
    return idled
}

async void main() {
    long idled = await drives(200000)
    print(idled > 0)
}
"#;
    const WATCH: &str = "static bool sg_pool_watch(void) {\n";
    let c = sg::emit_c(PROGRAM, "no-wake-is-lost.sg", true).unwrap();
    assert_eq!(c.matches(WATCH).count(), 1, "the look of the clock's thread at the pool is not where this test leaves it out");
    let c = format!("#define SG_POOL_REST 0\n{}", c.replace(WATCH, &format!("{WATCH}    if (sg_pool.threads > 0) return true;\n")));
    c_ends_on_two_threads(&c, "no-wake-is-lost", "true\n", "a task was put for a thread that went to sleep, and nobody woke it");
    const PARK: &str = "static bool sg_pool_park(sg_worker* w, bool searching) {\n";
    assert_eq!(c.matches(PARK).count(), 1, "a thread of the pool does not go to sleep where this test has it wait");
    let c = c.replace(PARK, &format!("{PARK}    for (int64_t end = sg_monotonic() + 20000; !searching && sg_monotonic() < end;) sg_pause();\n"));
    c_ends_on_two_threads(&c, "no-wake-is-lost-slowly", "true\n", "a task was put for a thread that went to sleep without a search, and nobody woke it");
}

/// A task from outside the pool ends the rest of a thread of the pool (choice 4129), which here would last
/// ten seconds. A pool of two threads: in each round one runs a hundred brief tasks, beside which the other
/// rests, and then computes until the task has run that `main` puts, after waits of many lengths.
/// Without the word to the one that rests the first round took the ten seconds. It runs once more with 20
/// microseconds between the last search of a thread and its rest, where `main` finds nobody to tell:
/// with no look at the shared queue after that, a round took them in each run.
#[cfg(not(windows))]
#[test]
fn compiled_a_task_from_outside_ends_a_rest() {
    const PROGRAM: &str = r#"async void echoes(Channel<long> asked, Sender<long> back) {
    while true {
        var i = await asked.receiveAsync()
        if i is null {
            return
        }
        _ = await back.sendAsync(i)
    }
}

async void answers(Channel<long> asked, shared atomic long done) {
    while true {
        var i = await asked.receiveAsync()
        if i is null {
            return
        }
        done.store(i)
    }
}

async void drives(shared atomic long ready, shared atomic long done, shared atomic long stop) {
    var asked = Channel<long>(1)
    var back = Channel<long>(1)
    var ask = asked.sender()
    var tasks = TaskGroup()
    tasks.add(echoes(asked, back.sender()))
    long round = 0
    while stop.load() == 0 {
        round += 1
        for i in 0..100 {
            _ = await ask.sendAsync(i)
            _ = await back.receiveAsync()
        }
        ready.store(round)
        while done.load() < round {
        }
    }
    ask = Channel<long>(1).sender()
    await tasks.whenAll()
}

void main() {
    long zero = 0
    var ready = new shared atomic zero
    var done = new shared atomic zero
    var stop = new shared atomic zero
    var asked = Channel<long>(1)
    var ask = asked.sender()
    var tasks = TaskGroup()
    tasks.add(answers(asked, share done))
    tasks.add(drives(share ready, share done, share stop))
    long random = 1
    long idled = 0
    long longest = 0
    var start = Instant.now()
    for round in 1..30001 {
        while ready.load() < round {
        }
        random = (random * 1103515245 + 12345) % 2147483648
        long most = 1
        for _ in 0..random / 4096 % 13 {
            most *= 2
        }
        long x = 1
        for i in 0..random / 65536 % most {
            x = (x * 31 + i) % 1000003
        }
        idled += x % 2
        if round == 30000 || start.elapsed().nanoseconds() > 5000000000 {
            stop.store(1)
        }
        var sent = Instant.now()
        _ = ask.send(round)
        while done.load() < round {
        }
        long took = sent.elapsed().nanoseconds()
        longest = took > longest ? took : longest
        if stop.load() == 1 {
            break
        }
    }
    ask = Channel<long>(1).sender()
    tasks.whenAll().wait()
    print(idled >= 0 && longest < 5000000000)
}
"#;
    const WHY: &str = "a task from outside the pool waited while a thread rested";
    let c = format!("#define SG_POOL_REST 10000000000\n{}", sg::emit_c(PROGRAM, "ends-a-rest.sg", true).unwrap());
    c_ends_on_two_threads(&c, "ends-a-rest", "true\n", WHY);
    const RESTS: &str = "    sg_nap_init(&nap);\n    sg_nap* none = NULL;\n";
    assert_eq!(c.matches(RESTS).count(), 1, "a thread of the pool does not begin to rest where this test has it wait");
    let c = c.replace(RESTS, &format!("{RESTS}    for (int64_t end = sg_monotonic() + 20000; sg_monotonic() < end;) sg_pause();\n"));
    c_ends_on_two_threads(&c, "ends-a-rest-slowly", "true\n", WHY);
}

/// No thread of the pool rests beside tasks that each compute for a while: the next wave of them needs it at once
/// (choice 4129), nor between waves of sixteen that compute for ten microseconds each, where the few short tasks at
/// the end of a wave once passed for all of it. The program ends with 3 where one rests. Beside tasks that only pass
/// items on, one does.
#[cfg(not(windows))]
#[test]
fn compiled_nobody_rests_beside_long_tasks() {
    const PROGRAM: &str = r#"long computed(long place, long steps) {
    ulong x = (ulong)place
    for _ in 0..steps {
        x = (x ^ (x >> 31)).wrappingMultiply(0x9E3779B97F4A7C15).wrappingAdd(1)
    }
    return (long)(x & 1023)
}
async void works(Channel<long> jobs, Sender<long> answers, long steps) {
    while true {
        var job = await jobs.receiveAsync()
        if job is null {
            return
        }
        _ = await answers.sendAsync(computed(job, steps))
    }
}
async void main(List<string> args) {
    long parts = long.parse(args[0]) ?? 0
    long steps = long.parse(args[1]) ?? 0
    long rounds = long.parse(args[2]) ?? 0
    var jobs = Channel<long>((nint)parts)
    var out = jobs.sender()
    var answers = Channel<long>((nint)parts)
    var group = TaskGroup()
    for _ in 0..parts {
        group.add(works(jobs.clone(), answers.sender(), steps))
    }
    long sum = 0
    for r in 0..rounds {
        for i in 0..parts {
            _ = await out.sendAsync(r + i)
        }
        for _ in 0..parts {
            sum += await answers.receiveAsync() ?? 0
        }
    }
    out = Channel<long>(1).sender()
    await group.whenAll()
    print(sum)
}
"#;
    const RESTS: &str = "sg_nap_sleep(&nap, SG_POOL_REST)";
    let c = sg::emit_c(PROGRAM, "nobody-rests.sg", true).unwrap();
    assert_eq!(c.matches(RESTS).count(), 1, "a thread of the pool does not rest where this test ends the program");
    let c = c.replace(RESTS, "(_exit(3), false)");
    let program = compile_c_on_threads(&c, 4, "nobody-rests");
    for (parts, steps, rounds, ends_with) in [("4", "100000", "200", 0), ("16", "8000", "4000", 0), ("4", "0", "1000000", 3)] {
        let ran = std::process::Command::new(&program).args([parts, steps, rounds]).output().unwrap();
        assert_eq!(ran.status.code(), Some(ends_with), "{parts} parts of {steps} steps each");
    }
}

/// Of the tasks that wait on the queue the threads of the pool share, the one woken last goes first,
/// three in a row at most, and then the oldest (choice 4116). `main` wakes them, a thread outside the
/// pool, of whose three threads two are held to the end. The third is let go when 0 and 1 wait, and
/// each task from 1 on keeps it until the next one waits too: so 0, the oldest, stands behind three. A task
/// called without `await` runs beside `main`, which goes on once each has begun: when the three that hold have
/// the three threads, no other is still on its way to its wait.
#[test]
fn compiled_newest_from_outside_goes_first() {
    const PROGRAM: &str = r#"async void holds(Channel<long> gate, shared atomic long begun, shared atomic long held, shared atomic long letGo, long until) {
    _ = begun.fetchAdd(1)
    _ = await gate.receiveAsync()
    _ = held.fetchAdd(1)
    while letGo.load() < until {
    }
}

async void runs(long number, Channel<long> gate, shared atomic long begun, shared atomic long started, shared atomic long woken, Sender<long> order) {
    _ = begun.fetchAdd(1)
    _ = await gate.receiveAsync()
    _ = await order.sendAsync(number)
    if number > 0 {
        started.store(number)
        while woken.load() <= number {
        }
    }
}

void main() {
    long zero = 0
    var begun = new shared atomic zero
    var held = new shared atomic zero
    var letGo = new shared atomic zero
    var started = new shared atomic zero
    var woken = new shared atomic zero
    var order = Channel<long>(8)
    var tasks = TaskGroup()
    var gates = List<Sender<long>>()
    for i in 0..3 {
        var gate = Channel<long>(1)
        gates.add(gate.sender())
        tasks.add(holds(gate, share begun, share held, share letGo, i == 0 ? 1 : 2))
    }
    for number in 0..6 {
        var gate = Channel<long>(1)
        gates.add(gate.sender())
        tasks.add(runs(number, gate, share begun, share started, share woken, order.sender()))
    }
    while begun.load() < 9 {
    }
    for i in 0..3 {
        _ = gates[i].send(0)
        while held.load() <= i {
        }
    }
    _ = gates[3].send(0)
    _ = gates[4].send(0)
    letGo.store(1)
    for number in 1..6 {
        while started.load() < number {
        }
        if number < 5 {
            _ = gates[number + 4].send(0)
        }
        woken.store(number + 1)
    }
    for _ in 0..6 {
        print($"{order.receive() ?? -1}")
    }
    letGo.store(2)
    tasks.whenAll().wait()
}
"#;
    let c = sg::emit_c(PROGRAM, "newest-goes-first.sg", true).unwrap();
    c_ends_on_threads(&c, 3, "newest-goes-first", "1\n2\n3\n0\n4\n5\n", "a task that waited for a thread of the pool got none");
}

/// A program compiled as `stem` with a pool of two threads, held to what it prints and to ending
/// within 20 seconds; `why` says what went wrong when it does not.
fn ends_on_two_threads(program: &str, stem: &str, prints: &str, why: &str) {
    c_ends_on_two_threads(&sg::emit_c(program, &format!("{stem}.sg"), true).unwrap(), stem, prints, why);
}

/// The same for a program in C.
fn c_ends_on_two_threads(c: &str, stem: &str, prints: &str, why: &str) {
    c_ends_on_threads(c, 2, stem, prints, why);
}

/// The program of this C, with a pool of so many threads.
fn compile_c_on_threads(c: &str, threads: usize, stem: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("compiled");
    std::fs::create_dir_all(&work).unwrap();
    let (c_file, binary) = (work.join(format!("{stem}.c")), program_at(&work, stem));
    std::fs::write(&c_file, c).unwrap();
    let cc = c_command().args(["-std=c11", "-O1"]).arg(format!("-DSG_POOL_MOST={threads}")).args(warnings("")).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
    assert!(cc.status.success(), "the C compiler rejected {stem}:\n{}", String::from_utf8_lossy(&cc.stderr));
    binary
}

/// The same with a pool of so many threads.
fn c_ends_on_threads(c: &str, threads: usize, stem: &str, prints: &str, why: &str) {
    let binary = compile_c_on_threads(c, threads, stem);
    let mut child = std::process::Command::new(&binary).stdout(std::process::Stdio::piped()).spawn().unwrap();
    let started = std::time::Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() > std::time::Duration::from_secs(20) {
            let _ = child.kill();
            panic!("{stem} still ran after 20 seconds: {why}");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let mut out = String::new();
    std::io::Read::read_to_string(&mut child.stdout.take().unwrap(), &mut out).unwrap();
    assert!(status.success(), "{stem} failed: {out}");
    assert_eq!(out, prints);
}

/// A program of one file compiled into `target/compiled` as `stem`, held to the warnings.
fn build_compiled(source: &str, stem: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("compiled");
    std::fs::create_dir_all(&work).unwrap();
    let (c_file, binary) = (work.join(format!("{stem}.c")), program_at(&work, stem));
    std::fs::write(&c_file, sg::emit_c(source, &format!("{stem}.sg"), true).unwrap()).unwrap();
    let cc = c_command().args(["-std=c11", "-O1"]).args(warnings("")).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
    assert!(cc.status.success(), "the C compiler rejected {stem}:\n{}", String::from_utf8_lossy(&cc.stderr));
    binary
}

#[test]
fn compiled_input_cancel() {
    let binary = build_compiled(INPUT_CANCEL, "input-cancel");
    let mut child = std::process::Command::new(&binary)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let errors = child.stderr.take().unwrap();
    let stdin = child.stdin.take().unwrap();
    let first = feed_after_cancel(errors, stdin);
    let run = child.wait_with_output().unwrap();
    assert_eq!(first.as_deref(), Ok("first: cancelled"));
    assert_eq!(String::from_utf8_lossy(&run.stdout), "then: true late\n");
    assert!(run.status.success());
}

#[test]
fn interpreted_input_cancel() {
    let (input, mut feeder) = std::io::pipe().unwrap();
    let (errors, mut err) = std::io::pipe().unwrap();
    let running = std::thread::spawn(move || {
        let mut out = Vec::new();
        let world = sg::World { args: Vec::new(), input: Box::new(input), input_is_terminal: false, input_waits: true, err_colour: false, output_is_terminal: false, err_is_terminal: false, own_streams: false, err: &mut err };
        let result = sg::run_sources_in(&sg::Sources::single(INPUT_CANCEL, ""), &mut out, world);
        (result.is_ok(), String::from_utf8(out).unwrap())
    });
    let first = feed_after_cancel(errors, &mut feeder);
    drop(feeder);
    let (ok, out) = running.join().unwrap();
    assert_eq!(first.as_deref(), Ok("first: cancelled"));
    assert_eq!(out, "then: true late\n");
    assert!(ok);
}

/// Async programs on the network, on processes and on threads, compiled with a pool of one
/// thread and of two (`SG_POOL_MOST`, which no program sets): the thread that waits on the loop
/// of the network is then soon the only one, and a task that a thread outside the pool wakes
/// meanwhile has to wake the loop to run; and a thousand tasks woken at once fill the queue of a
/// thread (`ok_pool_queues`). Under the thread sanitizer when it is there. Then once more
/// with the pauses of `-DSG_PAUSE_WAKES` (see `ok_wake_races`), under the thread sanitizer and
/// under the address sanitizer: a task freed while the thread that ended its wait still wakes
/// it is seen there. In those the threads with little to do are looked for each millisecond, not
/// each second, so that one after another is woken all the time to give back what it holds (choice
/// 4615). And on Linux those with a loop of the network so that any task is a long one, and so that
/// they are now long and now not (choice 4426): the threads then sleep on all the loops together, or
/// go from the one sleep to the other.
#[test]
fn compiled_small_pools() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-pools");
    std::fs::create_dir_all(&work).unwrap();
    let sanitizers = std::env::var_os("SG_NO_SANITIZERS").is_none();
    let stems = ["ok_net_wakes_from_thread", "ok_pool_queues", "ok_net_echo", "ok_net_cancel", "ok_net_cancel_loses_nothing", "ok_net_reader_fill", "ok_net_slots", "ok_net_takes_turns", "ok_udp_async", "ok_async_results", "ok_process_async", "ok_process_cancel", "ok_wake_races", "ok_lock_when_async", "ok_lock_when_handed_on", "ok_channel_async", "ok_select_async", "ok_channel_hand_over", "ok_limits_on_every_thread"];
    // Those with the most tasks also as a release build has them, with the blocks of ended tasks kept for the next ones.
    let kept_stems = ["ok_pool_queues", "ok_async_results", "ok_wake_races", "ok_channel_async", "ok_select_async", "ok_limits_on_every_thread"];
    // How long a long task is, how much more it takes than that to be sure (`sg_pool_lengths`), and the most events a round of
    // a loop takes: with one, what is left on the loop has to be told of again.
    let lengths = if cfg!(target_os = "linux") { &[Some(("long", 0, 1, 1)), Some(("long-or-not", 1_000_000, 1, 64))][..] } else { &[] };
    // (the program, the most threads of the pool, the pauses, the address sanitizer in place of the thread one, the blocks kept, the lengths)
    let mut builds = Vec::new();
    for stem in stems {
        let source = std::fs::read_to_string(root.join("tests/cases").join(format!("{stem}.sg"))).unwrap();
        std::fs::write(work.join(format!("{stem}.c")), sg::emit_c(&source, &format!("{stem}.sg"), true).unwrap()).unwrap();
        if kept_stems.contains(&stem) {
            std::fs::write(work.join(format!("{stem}-kept.c")), sg::emit_c(&source, &format!("{stem}.sg"), false).unwrap()).unwrap();
        }
        for (most, paused, address, kept) in [(1, false, false, false), (2, false, false, false), (2, true, false, false), (2, true, true, false), (2, true, false, true)] {
            if paused && !sanitizers || kept && !kept_stems.contains(&stem) {
                continue;
            }
            builds.push((stem, most, paused, address, kept, None));
            if most == 2 && !kept && ["ok_net", "ok_udp", "ok_process"].iter().any(|on_loop| stem.starts_with(on_loop)) {
                builds.extend(lengths.iter().map(|&length| (stem, most, paused, address, kept, length)));
            }
        }
    }
    let failures: Vec<String> = in_parallel(&builds, |&(stem, most, paused, address, kept, length)| {
        let expected = std::fs::read_to_string(root.join("tests/cases").join(format!("{stem}.out"))).unwrap();
        let c_file = work.join(format!("{stem}{}.c", if kept { "-kept" } else { "" }));
        let label = format!("{stem}-{most}{}{}{}", if paused { "-paused" } else { "" }, if address { "-address" } else { "" }, if kept { "-kept" } else { "" });
        let label = length.map_or(label.clone(), |(name, ..)| format!("{label}-{name}"));
        let binary = program_at(&work, &label);
        let mut cc = c_command();
        cc.args(["-std=c11", "-O1", "-g"]).arg(format!("-DSG_POOL_MOST={most}"));
        if kept {
            cc.arg("-DSG_BLOCKS_KEPT=1");
        }
        if paused {
            // There every second call of the network in a run makes way for the other tasks first (choice 4705).
            cc.args(["-DSG_PAUSE_WAKES", "-DSG_CALM_LOOK=1000000", "-DSG_AT_ONCE_MOST=0", "-DSG_AT_ONCE_EVERY=2"]);
        }
        if let Some((_, task, sure, events)) = length {
            cc.args([format!("-DSG_LONG_TASK={task}"), format!("-DSG_LONG_SURE={sure}"), format!("-DSG_LOOP_EVENTS={events}")]);
        }
        // As in `compiled`, the thread sanitizer's build is not held to the warnings: gcc warns
        // that it does not follow `atomic_thread_fence`, which the counts of `shared` use.
        // Windows has no thread sanitizer: there the others look.
        if sanitizers && (cfg!(windows) || address) {
            cc.args(sanitizer_flags(&work));
        } else if sanitizers {
            cc.args(["-fsanitize=thread", BLOCK_SITES]);
        } else {
            cc.args(warnings(stem));
        }
        let built = cc.arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected {stem}:\n{}", String::from_utf8_lossy(&built.stderr));
        // On Linux once on the rings of io_uring and once on epoll (choice 4419).
        let ways: &[&str] = if cfg!(target_os = "linux") && stem.starts_with("ok_net") { &["", "off"] } else { &[""] };
        ways.iter().find_map(|way| {
            let run = output_within(std::process::Command::new(&binary).current_dir(&work).env("PATH", tool_path()).env("SG_IO_URING", way), &label);
            let actual = format!("{}{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr), exit_line(run.status.code()));
            (actual != expected).then(|| format!("--- {label}, SG_IO_URING={way}\nexpected:\n{expected}\nactual:\n{actual}"))
        })
    })
    .into_iter()
    .flatten()
    .collect();
    if sanitizers && cfg!(windows) {
        eprintln!("thread sanitizer: not on Windows; the programs of small pools ran under the others");
    }
    assert!(failures.is_empty(), "{} program(s) differ:\n{}", failures.len(), failures.join("\n"));
}

/// A source made with `after` let go while the clock cancels it (`tests/clock/let_go.sg`), with
/// the pauses of `-DSG_PAUSE_WAKES`, under the address sanitizer and the thread sanitizer: the
/// clock waits between taking the source off and cancelling it, and the program lets the source
/// go there, in every round. The two then agree on which of them frees it, and it is freed once
/// and read by neither after that. Compiled only: the interpreter's clock cancels a source when a
/// task waits, not while a loop looks at it.
#[test]
fn compiled_source_let_go_as_it_fires() {
    clock_program("let_go", "20 rounds\ndone\n");
}

/// A source whose time is moved (`cancelAfter`) while the clock is about to cancel it
/// (`tests/clock/moved.sg`), built the same way, so that the clock waits between looking at the
/// time and cancelling: the time before never cancels a source that `cancelAfter` left uncancelled.
#[test]
fn compiled_source_moved_as_it_fires() {
    clock_program("moved", "cancelled by a time that was moved: 0\n");
}

/// A source whose time was moved, let go of while the clock puts it back for the later time
/// (`tests/clock/put_back.sg`), built the same way (choice 4659): the clock has done with the source
/// before it is freed. Once it was back on the clock whoever let it go last freed it, and the clock
/// wrote to it once more.
#[test]
fn compiled_source_let_go_as_it_is_put_back() {
    clock_program("put_back", "40 rounds\n");
}

/// Builds `tests/clock/{name}.sg` as it is and, with the pauses of `-DSG_PAUSE_WAKES`, under the
/// address sanitizer and the thread sanitizer, and asks each to print `expected`.
fn clock_program(name: &str, expected: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join(format!("compiled-clock-{name}"));
    std::fs::create_dir_all(&work).unwrap();
    let source = std::fs::read_to_string(root.join(format!("tests/clock/{name}.sg"))).unwrap();
    let c_file = work.join(format!("{name}.c"));
    std::fs::write(&c_file, sg::emit_c(&source, &format!("{name}.sg"), true).unwrap()).unwrap();
    let sanitizers = std::env::var_os("SG_NO_SANITIZERS").is_none();
    // (the label, the flags of the sanitizer)
    let mut builds: Vec<(&str, Vec<String>)> = vec![("plain", Vec::new())];
    if sanitizers {
        builds.push(("paused-address", sanitizer_flags(&work)));
        if !cfg!(windows) {
            builds.push(("paused-thread", vec!["-fsanitize=thread".to_string(), BLOCK_SITES.to_string()]));
        }
    }
    let failures: Vec<String> = in_parallel(&builds, |(label, flags)| {
        let binary = program_at(&work, &format!("{name}-{label}"));
        let mut cc = c_command();
        cc.args(["-std=c11", "-O1", "-g"]);
        if label.starts_with("paused") {
            cc.arg("-DSG_PAUSE_WAKES");
        }
        let built = cc.args(flags).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected {name}.sg ({label}):\n{}", String::from_utf8_lossy(&built.stderr));
        let run = output_within(&mut std::process::Command::new(&binary), &format!("{name}-{label}"));
        let actual = format!("{}{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr), exit_line(run.status.code()));
        (actual != expected).then(|| format!("--- {name} ({label})\n{actual}"))
    })
    .into_iter()
    .flatten()
    .collect();
    if sanitizers && cfg!(windows) {
        eprintln!("thread sanitizer: not on Windows; {name}.sg ran under the others");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Delays and sources that cancel themselves across a sleep of the machine (`tests/clock/asleep.sg`),
/// made up by `-DSG_TEST_SLEEPS=500`: the monotonic clock stands still for half a second, as it
/// does on Linux and macOS while the machine sleeps. Each delay counts on the clock of `Instant`,
/// so `Instant` sees its whole time go by, and the four end in the order of their times before a
/// source set to cancel later. With macOS's `CLOCK_MONOTONIC` for delays, which goes on while the
/// machine sleeps, every line said `false`, and on a Mac that slept every delay due meanwhile ended
/// at once when it woke (choice 3211). Compiled only: the sleep is made up in the C of the runtime.
#[test]
fn compiled_delays_stop_while_the_machine_sleeps() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-asleep");
    std::fs::create_dir_all(&work).unwrap();
    let source = std::fs::read_to_string(root.join("tests/clock/asleep.sg")).unwrap();
    let c_file = work.join("asleep.c");
    std::fs::write(&c_file, sg::emit_c(&source, "asleep.sg", true).unwrap()).unwrap();
    let expected = "a source made with after of 300 ms: true\na delay of 600 ms: true\na source given cancelAfter of 900 ms: true\na delay of 1200 ms: true\nall ended before the source of 1600 ms cancelled\n";
    let sanitizers = std::env::var_os("SG_NO_SANITIZERS").is_none();
    // (the label, the flags of the sanitizer)
    let mut builds: Vec<(&str, Vec<String>)> = vec![("plain", Vec::new())];
    if sanitizers {
        builds.push(("address", sanitizer_flags(&work)));
        if !cfg!(windows) {
            builds.push(("thread", vec!["-fsanitize=thread".to_string(), BLOCK_SITES.to_string()]));
        }
    }
    let failures: Vec<String> = in_parallel(&builds, |(label, flags)| {
        let binary = program_at(&work, &format!("asleep-{label}"));
        let mut cc = c_command();
        cc.args(["-std=c11", "-O1", "-g", "-DSG_TEST_SLEEPS=500"]);
        let built = cc.args(flags).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected asleep.sg ({label}):\n{}", String::from_utf8_lossy(&built.stderr));
        let run = output_within(&mut std::process::Command::new(&binary), &format!("asleep-{label}"));
        let actual = format!("{}{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr), exit_line(run.status.code()));
        (actual != expected).then(|| format!("--- asleep ({label})\n{actual}"))
    })
    .into_iter()
    .flatten()
    .collect();
    if sanitizers && cfg!(windows) {
        eprintln!("thread sanitizer: not on Windows; the delays across a sleep ran under the others");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// `makeUnique` beside tasks that look at the value and own it (`ok_shared_make_unique_tasks`),
/// with the moment in which it counts the owners held open (`SG_ALONE_WAIT` turns of the other
/// threads): one that looked could become an owner in it and let its look go, and an owner make a
/// new look. Counted in two steps, or with a new look not waiting for the count, the value was
/// changed under a reader or freed while owned, which the address sanitizer stops at.
#[test]
fn compiled_make_unique_with_the_count_held() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-alone");
    std::fs::create_dir_all(&work).unwrap();
    let case = root.join("tests/cases/ok_shared_make_unique_tasks.sg");
    let expected = std::fs::read_to_string(case.with_extension("out")).unwrap();
    let c_file = work.join("alone.c");
    std::fs::write(&c_file, sg::emit_c(&std::fs::read_to_string(&case).unwrap(), "alone.sg", true).unwrap()).unwrap();
    let sanitizers = std::env::var_os("SG_NO_SANITIZERS").is_none();
    // (the label, the flags of the sanitizer)
    let mut builds: Vec<(&str, Vec<String>)> = vec![("held", Vec::new())];
    if sanitizers {
        builds.push(("held-address", sanitizer_flags(&work)));
        if !cfg!(windows) {
            builds.push(("held-thread", vec!["-fsanitize=thread".to_string(), BLOCK_SITES.to_string()]));
        }
    }
    let failures: Vec<String> = in_parallel(&builds, |(label, flags)| {
        let binary = program_at(&work, &format!("alone-{label}"));
        let mut cc = c_command();
        cc.args(["-std=c11", "-O1", "-g", "-DSG_ALONE_WAIT=50"]);
        let built = cc.args(flags).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected ok_shared_make_unique_tasks.sg ({label}):\n{}", String::from_utf8_lossy(&built.stderr));
        let run = output_within(&mut std::process::Command::new(&binary), &format!("alone-{label}"));
        let actual = format!("{}{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr), exit_line(run.status.code()));
        (actual != expected).then(|| format!("--- makeUnique with the count held ({label})\n{actual}"))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The lock and the condition of the runtime on their own (`tests/runtime/lock.c`), after the C of
/// a small program with tasks: a lock freed as soon as the last thread gave it back, a queue with
/// waits that have an end, locks held for long, and one thread that takes a lock again at once, all
/// the time; a thread that is told awake, asleep or as it goes to sleep, by one or by two; and the clock of delays, which
/// only a delay sooner than the one it sleeps for wakes. Also with `-O2` and `-O3`, where a compiler that took a lock for a call that leaves a
/// `static` as it was would keep it in a register (GCC did, where glibc shows its `syscall`), and with no wait awake, as on one core.
#[test]
fn compiled_locks_alone() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-locks");
    std::fs::create_dir_all(&work).unwrap();
    let program = "int one() {\n    return 1\n}\n\nvoid main() {\n    print(Task.run(one).wait())\n}\n";
    let runtime = sg::emit_c(program, "lock.sg", true).unwrap();
    let own = std::fs::read_to_string(root.join("tests/runtime/lock.c")).unwrap();
    let c_file = work.join("lock.c");
    std::fs::write(&c_file, format!("#define main sg_program_main\n{runtime}\n{own}")).unwrap();
    let flags = |words: &[&str]| words.iter().map(|word| word.to_string()).collect::<Vec<_>>();
    // (the label, the flags)
    let mut builds: Vec<(&str, Vec<String>)> = vec![
        ("plain", [flags(&["-O1"]), warnings("lock")].concat()),
        ("fast", flags(&["-O2", "-D_GNU_SOURCE"])),
        ("faster", flags(&["-O3", "-D_GNU_SOURCE"])),
        ("one-core", flags(&["-O2", "-DSG_LOOKS=0"])),
    ];
    if std::env::var_os("SG_NO_SANITIZERS").is_none() {
        builds.push(("address", [flags(&["-O1"]), sanitizer_flags(&work)].concat()));
        if !cfg!(windows) {
            builds.push(("thread", flags(&["-O1", "-fsanitize=thread", BLOCK_SITES])));
        }
    }
    let failures: Vec<String> = in_parallel(&builds, |(label, flags)| {
        let binary = program_at(&work, &format!("lock-{label}"));
        let mut cc = c_command();
        let built = cc.args(["-std=c11", "-g"]).args(flags).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected lock.c ({label}):\n{}", String::from_utf8_lossy(&built.stderr));
        let run = output_within(&mut std::process::Command::new(&binary), &format!("lock-{label}"));
        let actual = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        (actual.trim_end() != "ok" || !run.status.success()).then(|| format!("--- the lock of the runtime ({label}), {}\n{actual}", exit_line(run.status.code())))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The blocks of tasks that ended, which the threads of the pool of a release build keep for the next ones
/// (`tests/runtime/blocks.c`), after the C of a small program with tasks: nine threads that start tasks and end those of
/// the others, and what each keeps, and what is on its way from one to another, counted after.
#[test]
fn compiled_blocks_kept() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-blocks");
    std::fs::create_dir_all(&work).unwrap();
    let program = "int one() {\n    return 1\n}\n\nvoid main() {\n    print(Task.run(one).wait())\n}\n";
    let runtime = sg::emit_c(program, "blocks.sg", false).unwrap();
    let own = std::fs::read_to_string(root.join("tests/runtime/blocks.c")).unwrap();
    let c_file = work.join("blocks.c");
    std::fs::write(&c_file, format!("#define main sg_program_main\n{runtime}\n{own}")).unwrap();
    // (the label, the flags)
    let mut builds: Vec<(&str, Vec<String>)> = vec![("plain", vec!["-O2".to_string()])];
    if std::env::var_os("SG_NO_SANITIZERS").is_none() {
        builds.push(("address", [vec!["-O1".to_string()], sanitizer_flags(&work)].concat()));
        if !cfg!(windows) {
            builds.push(("thread", ["-O1", "-fsanitize=thread", BLOCK_SITES].map(String::from).to_vec()));
        }
    }
    let failures: Vec<String> = in_parallel(&builds, |(label, flags)| {
        let binary = program_at(&work, &format!("blocks-{label}"));
        let mut cc = c_command();
        let built = cc.args(["-std=c11", "-g", "-DSG_BLOCKS_KEPT=1"]).args(flags).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected blocks.c ({label}):\n{}", String::from_utf8_lossy(&built.stderr));
        let run = output_within(&mut std::process::Command::new(&binary), &format!("blocks-{label}"));
        let actual = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        (actual.trim_end() != "ok" || !run.status.success()).then(|| format!("--- the blocks of tasks ({label}), {}\n{actual}", exit_line(run.status.code())))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The thread of `main` is in lists of the runtime that others read until the process is gone: as the process ends,
/// `tests/runtime/ends.c` reads them, after the C of a small program with tasks.
#[test]
fn compiled_main_stays_to_the_end() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-ends");
    std::fs::create_dir_all(&work).unwrap();
    let program = "int one() {\n    return 1\n}\n\nvoid main() {\n    print(Task.run(one).wait())\n}\n";
    let runtime = sg::emit_c(program, "ends.sg", true).unwrap();
    let own = std::fs::read_to_string(root.join("tests/runtime/ends.c")).unwrap();
    let c_file = work.join("ends.c");
    std::fs::write(&c_file, format!("{runtime}\n{own}")).unwrap();
    // (the label, the flags)
    let mut builds: Vec<(&str, Vec<String>)> = vec![("plain", vec!["-O2".to_string()])];
    if std::env::var_os("SG_NO_SANITIZERS").is_none() {
        builds.push(("address", [vec!["-O1".to_string()], sanitizer_flags(&work)].concat()));
        if !cfg!(windows) {
            builds.push(("thread", ["-O1", "-fsanitize=thread", BLOCK_SITES].map(String::from).to_vec()));
        }
    }
    let failures: Vec<String> = in_parallel(&builds, |(label, flags)| {
        let binary = program_at(&work, &format!("ends-{label}"));
        let mut cc = c_command();
        let built = cc.args(["-std=c11", "-g"]).args(flags).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected ends.c ({label}):\n{}", String::from_utf8_lossy(&built.stderr));
        let run = output_within(&mut std::process::Command::new(&binary), &format!("ends-{label}"));
        let actual = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr)).replace('\r', "");
        (actual != "1\nlooked\n" || !run.status.success()).then(|| format!("--- the end of `main` ({label}), {}\n{actual}", exit_line(run.status.code())))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A table whose keys lie far from their place goes over to SipHash (choice 4135). `ok_table_keys_that_meet.sg` is built with
/// seeds of zero for the quick hash, where its keys meet in one place, and each table says so as it goes over: what the
/// program prints is what it prints with seeds drawn when it starts, where no table goes over. A table of numbers keeps the
/// quick hash and only grows slow.
#[test]
fn compiled_tables_go_over() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-tables");
    std::fs::create_dir_all(&work).unwrap();
    let case = root.join("tests/cases/ok_table_keys_that_meet.sg");
    let expected = std::fs::read_to_string(case.with_extension("out")).unwrap().replace('\r', "");
    let program = std::fs::read_to_string(&case).unwrap();
    let mut runtime = sg::emit_c(&program, "ok_table_keys_that_meet.sg", true).unwrap();
    // Each table that goes over says its type.
    let guard = "SG_COLD static void sg_guard_";
    let tables: Vec<String> = runtime.split(guard).skip(1).map(|rest| rest[..rest.find('(').unwrap()].to_string()).collect();
    assert_eq!(tables.len(), 10, "a map and a set for each kind of key that is not a number: {tables:?}");
    for table in &tables {
        let head = format!("{guard}{table}(sg_{table}* m) {{");
        assert!(runtime.contains(&head), "the table `{table}` goes over so");
        runtime = runtime.replacen(&head, &format!("{head}\n    fputs(\"over {table}\\n\", stderr);"), 1);
    }
    let drawn = "sg_entropy((uint8_t*)sg_seed, sizeof sg_seed, \"  when the program started\\n\");";
    assert!(runtime.contains(drawn), "the seeds are drawn so");
    let zero = runtime.replacen(drawn, "sg_entropy((uint8_t*)(sg_seed + 2), sizeof sg_seed / 2, \"\");", 1);
    std::fs::write(work.join("drawn.c"), &runtime).unwrap();
    std::fs::write(work.join("zero.c"), zero).unwrap();
    // (the label, whose seeds, the flags)
    let mut builds: Vec<(&str, &str, Vec<String>)> = vec![("drawn", "drawn", vec!["-O2".to_string()]), ("zero", "zero", vec!["-O2".to_string()])];
    if std::env::var_os("SG_NO_SANITIZERS").is_none() {
        builds.push(("zero-address", "zero", [vec!["-O1".to_string()], sanitizer_flags(&work)].concat()));
    }
    let failures: Vec<String> = in_parallel(&builds, |(label, seeds, flags)| {
        let binary = program_at(&work, &format!("tables-{label}"));
        let mut cc = c_command();
        let built = cc.args(["-std=c11", "-g"]).args(flags).arg("-o").arg(&binary).args(c_input(&work.join(format!("{seeds}.c")))).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected the tables ({label}):\n{}", String::from_utf8_lossy(&built.stderr));
        // Two of ten thousand tables go over by chance (choice 4135), so one run in about 1,500: it is made again, with seeds of its own.
        let mut left = if *seeds == "drawn" { 3 } else { 0 };
        let run = loop {
            let run = output_within(&mut std::process::Command::new(&binary), &format!("tables-{label}"));
            if left == 0 || !run.stderr.starts_with(b"over ") {
                break run;
            }
            left -= 1;
        };
        let (printed, said) = (String::from_utf8_lossy(&run.stdout).replace('\r', ""), String::from_utf8_lossy(&run.stderr).replace('\r', ""));
        let over: std::collections::BTreeSet<&str> = said.lines().filter_map(|line| line.strip_prefix("over ")).collect();
        let all: std::collections::BTreeSet<&str> = if *seeds == "zero" { tables.iter().map(String::as_str).collect() } else { Default::default() };
        (printed != expected || over != all || !run.status.success())
            .then(|| format!("--- tables ({label}), {}\nwent over: {over:?}, and should: {all:?}\n{printed}{said}", exit_line(run.status.code())))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The threads of `Task.run` on their own (`tests/runtime/spare.c`), after the C of a small program with tasks. Those that
/// wait for the next task (choice 4099): one thread for tasks one after another, one for each of those that wait at once, as
/// many asleep as there are cores, the ones that end when no task comes or their stack was used deep, and a child of `fork`
/// made while many run. And the tasks that wait for a core (choice 4100): no more compute at once than there are cores, one
/// goes on where those before it wait, seen by the runtime or not, or never end, one that somebody waits for starts at once
/// while the others stay in line (choice 4101), but not before others that somebody waits for too (choice 4133), tasks that
/// compute are not taken for those before them, which waited (choice 4361), calls of C that sleep for less than the time
/// between two looks are seen to wait while a task beside them computes (choice 4362), and the count of the cores is even
/// after each. On macOS one that somebody waits for is a step ahead of the others, in a program started with `nice` too (choice 4364). With a time of a fifth of a millisecond the threads end just as they are given a task, and cores are taken away
/// just as their threads sleep and end.
#[test]
fn compiled_spare_threads() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-spares");
    std::fs::create_dir_all(&work).unwrap();
    let program = "int one() {\n    return 1\n}\n\nvoid main() {\n    print(Task.run(one).wait())\n}\n";
    let runtime = sg::emit_c(program, "spare.sg", true).unwrap();
    let own = std::fs::read_to_string(root.join("tests/runtime/spare.c")).unwrap();
    let c_file = work.join("spare.c");
    std::fs::write(&c_file, format!("#define main sg_program_main\n{runtime}\n#if !defined(_WIN32)\n#include <sys/wait.h>\n#endif\n{own}")).unwrap();
    let short = ["-DENDS_SOON", "-DSG_SPARE_NS=200000"];
    let flags = |words: &[&str]| words.iter().map(|word| word.to_string()).collect::<Vec<_>>();
    // (the label, the flags)
    let mut builds: Vec<(&str, Vec<String>)> = vec![
        ("plain", [flags(&["-O1"]), warnings("spare")].concat()),
        ("short", [flags(&["-O2"]), flags(&short)].concat()),
        ("one-core", flags(&["-O2", "-DSG_LOOKS=0"])),
        ("short-one-core", [flags(&["-O2", "-DSG_LOOKS=0"]), flags(&short)].concat()),
        ("no-look", flags(&["-O2", "-DNO_LOOK=1", "-DSG_TASKS_LOOK=3600000000000"])),
        ("looks", [flags(&["-O2", "-DSG_TASKS_LOOK=200000"]), flags(&short)].concat()),
    ];
    if std::env::var_os("SG_NO_SANITIZERS").is_none() {
        builds.push(("address", [flags(&["-O1"]), sanitizer_flags(&work)].concat()));
        builds.push(("short-address", [flags(&["-O1"]), flags(&short), sanitizer_flags(&work)].concat()));
        if !cfg!(windows) {
            builds.push(("thread", flags(&["-O1", "-fsanitize=thread", BLOCK_SITES])));
            builds.push(("short-thread", [flags(&["-O1", "-fsanitize=thread", BLOCK_SITES]), flags(&short)].concat()));
            builds.push(("looks-thread", [flags(&["-O1", "-fsanitize=thread", "-DSG_TASKS_LOOK=200000", BLOCK_SITES]), flags(&short)].concat()));
        }
    }
    let failures: Vec<String> = in_parallel(&builds, |(label, flags)| {
        let binary = program_at(&work, &format!("spare-{label}"));
        let mut cc = c_command();
        let built = cc.args(["-std=c11", "-g"]).args(flags).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected spare.c ({label}):\n{}", String::from_utf8_lossy(&built.stderr));
        let mut runs = vec![(format!("spare-{label}"), std::process::Command::new(&binary))];
        if cfg!(target_os = "macos") && *label == "no-look" {
            let mut niced = std::process::Command::new("nice");
            niced.args(["-n", "5"]).arg(&binary);
            runs.push((format!("spare-{label}-niced"), niced));
        }
        let told: Vec<String> = runs
            .iter_mut()
            .filter_map(|(name, command)| {
                let run = output_within(command, name);
                let actual = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
                (actual.trim_end() != "ok" || !run.status.success()).then(|| format!("--- the spare threads of the runtime ({name}), {}\n{actual}", exit_line(run.status.code())))
            })
            .collect();
        (!told.is_empty()).then(|| told.join("\n"))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Many async tasks that each await one of `Task.run`: no more of those compute at once than there are cores, since somebody
/// waits for each (choice 4133). Twice as many did while each of them could run ahead of its turn, and all of them ended
/// later. The clock's thread looks at none here, so all that may start one more is `main` before it sleeps: one round of
/// twenty without that is enough.
#[test]
fn compiled_awaited_tasks_keep_their_turn() {
    const PROGRAM: &str = r#"long computes(long steps, shared atomic long inside, shared atomic long most) {
    long now = inside.fetchAdd(1) + 1
    long seen = most.load()
    while now > seen {
        if most.compareExchange(seen, now) is Error(other) {
            seen = other
        } else {
            seen = now
        }
    }
    long x = steps
    for i in 0..steps {
        x = (x * 31 + i) % 1000003
    }
    _ = inside.fetchAdd(-1)
    return x
}

async long asks(shared atomic long inside, shared atomic long most) {
    await Task.delay(20)
    return await Task.run(computes, 1000000, share inside, share most)
}

void main() {
    long zero = 0
    long sum = 0
    for _ in 0..20 {
        var inside = new shared atomic zero
        var most = new shared atomic zero
        var asked = List<Task<long>>()
        for _ in 0..200 {
            asked.add(asks(share inside, share most))
        }
        for x in Task.whenAll(asked).wait() {
            sum += x
        }
        if most.load() <= Task.processorCount() {
            print("in their turn")
            return
        }
    }
    print($"more at once than there are cores {sum}")
}
"#;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-turns");
    std::fs::create_dir_all(&work).unwrap();
    let c_file = work.join("turns.c");
    std::fs::write(&c_file, sg::emit_c(PROGRAM, "turns.sg", false).unwrap()).unwrap();
    let binary = program_at(&work, "turns");
    let built = c_command().args(["-std=c11", "-O1", "-DSG_TASKS_LOOK=3600000000000"]).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
    assert!(built.status.success(), "the C compiler rejected turns.c:\n{}", String::from_utf8_lossy(&built.stderr));
    let ran = output_within(&mut std::process::Command::new(&binary), "turns");
    let said = String::from_utf8_lossy(&ran.stdout).replace("\r\n", "\n");
    assert!(ran.status.success() && said == "in their turn\n", "{}, wrote {said:?}\n{}", exit_line(ran.status.code()), String::from_utf8_lossy(&ran.stderr));
}

/// The end of a program while other threads want the lock of C's `stdout`, as a panic in another task does: by the end of
/// `main` and by `exit(3)`. C's library of Windows deletes that lock as it ends, and one run in six died there with an
/// access violation in place of its own status (choice 4104).
#[test]
fn compiled_end_while_others_write() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-ends");
    std::fs::create_dir_all(&work).unwrap();
    let wants = r#"
#if defined(_WIN32)
static DWORD WINAPI wants(void* unused) { (void)unused; for (;;) { _lock_file(stdout); _unlock_file(stdout); } }
__attribute__((constructor)) static void others_begin(void) { for (int i = 0; i < 6; i++) CreateThread(NULL, 0, wants, NULL, 0, NULL); }
#else
#include <pthread.h>
static void* wants(void* unused) { (void)unused; for (;;) { flockfile(stdout); funlockfile(stdout); } return NULL; }
__attribute__((constructor)) static void others_begin(void) { for (int i = 0; i < 6; i++) { pthread_t other; pthread_create(&other, NULL, wants, NULL); } }
#endif
"#;
    // (the label, the program, the status it ends with)
    let programs = [("main", "void main() {\n    print(\"one\")\n}\n", 0), ("exit", "void main() {\n    print(\"one\")\n    exit(3)\n}\n", 3)];
    let failures: Vec<String> = in_parallel(&programs, |&(label, program, status)| {
        let c_file = work.join(format!("{label}.c"));
        std::fs::write(&c_file, format!("{}\n{wants}", sg::emit_c(program, "ends.sg", false).unwrap())).unwrap();
        let binary = program_at(&work, &format!("ends-{label}"));
        let built = c_command().args(["-std=c11", "-O1"]).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected {label}.c:\n{}", String::from_utf8_lossy(&built.stderr));
        (0..60).find_map(|run| {
            let ended = output_within(&mut std::process::Command::new(&binary), &format!("ends-{label}"));
            let said = String::from_utf8_lossy(&ended.stdout).replace("\r\n", "\n");
            (ended.status.code() != Some(status) || said != "one\n").then(|| format!("--- the end by `{label}`, run {run}: {}, wrote {said:?}\n{}", exit_line(ended.status.code()), String::from_utf8_lossy(&ended.stderr)))
        })
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The code that does without the instructions of the processor, compiled: AES and GHASH without
/// tables, and the sums of SHA-256, SHA-512, CRC-32 and Adler-32 worked out bit by bit and word by word. A
/// machine that has the instructions runs none of it (on x86-64 the interpreter too goes through
/// the proven assembly), so the programs are built with `-DSG_NO_HARDWARE`, which finds none, and
/// held to the same `.out` files, alone and under the sanitizers.
#[test]
fn compiled_without_the_instructions() {
    let mut cases: Vec<PathBuf> = ["ok_aes_gcm", "ok_aes_gcm_wycheproof", "ok_aes_gcm_tasks"].iter().map(|stem| library_root().join("crypto").join(format!("{stem}.sg"))).collect();
    cases.extend(["ok_sha256", "ok_sha512", "ok_hmac", "ok_hkdf", "ok_crc32", "ok_checksum_hardware"].iter().map(|stem| Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases").join(format!("{stem}.sg"))));
    compiled_with("SG_NO_HARDWARE", &cases, "no-hardware");
}

/// P-256 on a processor with none of what its fast machine code asks for (choice 4420): on x86-64 the form of
/// s2n-bignum for any processor (`-DSG_NO_HARDWARE`; ARM64 has one form), and on both, as on a processor of
/// another kind, HACL\*'s C (`-DSG_NO_ASSEMBLY`). The vectors of Wycheproof are among the cases.
#[test]
fn compiled_with_the_other_forms_of_p256() {
    let cases: Vec<PathBuf> = ["ok_ecdsa_p256", "ok_ecdsa_p256_wycheproof", "ok_p256_ecdh", "ok_p256_ecdh_wycheproof"].iter().map(|stem| library_root().join("crypto").join(format!("{stem}.sg"))).collect();
    compiled_with("SG_NO_HARDWARE", &cases, "p256-no-hardware");
    compiled_with("SG_NO_ASSEMBLY", &cases, "p256-no-assembly");
}

/// P-384 on a processor with none of what its fast machine code asks for (choice 4433): on x86-64 the form of
/// s2n-bignum for any processor (`-DSG_NO_HARDWARE`; ARM64 has one form), and on both, as on a processor of
/// another kind, fiat-crypto's C under the points of `std` (`-DSG_NO_ASSEMBLY`). The vectors of Wycheproof are
/// among the cases.
#[test]
fn compiled_with_the_other_forms_of_p384() {
    let cases: Vec<PathBuf> = ["ok_ecdsa_p384", "ok_ecdsa_p384_wycheproof", "ok_ecdsa_p384_sha256_wycheproof", "ok_p384_ecdh", "ok_p384_ecdh_wycheproof"].iter().map(|stem| library_root().join("crypto").join(format!("{stem}.sg"))).collect();
    compiled_with("SG_NO_HARDWARE", &cases, "p384-no-hardware");
    compiled_with("SG_NO_ASSEMBLY", &cases, "p384-no-assembly");
}

/// RSA in the two forms the processor of the test does not run by itself (choice 4427): the machine code of
/// s2n-bignum in blocks of the other length (`-DSG_NO_HARDWARE`: on x86-64 those of a processor without BMI2 and
/// ADX, on ARM64 those of one with a slower multiplier), and HACL\*'s C, as on a processor of another kind
/// (`-DSG_NO_ASSEMBLY`). The vectors of Wycheproof are among the cases.
#[test]
fn compiled_with_the_other_forms_of_rsa() {
    let cases: Vec<PathBuf> = ["ok_rsa", "ok_rsa_keys_refused", "ok_rsa_pkcs1_wycheproof", "ok_rsa_pss_wycheproof", "ok_rsa_sign_wycheproof"].iter().map(|stem| library_root().join("crypto").join(format!("{stem}.sg"))).collect();
    compiled_with("SG_NO_HARDWARE", &cases, "rsa-no-hardware");
    compiled_with("SG_NO_ASSEMBLY", &cases, "rsa-no-assembly");
}

/// Ed25519 in the forms the processor of the test does not run by itself (choice 4428): on x86-64 the form of
/// s2n-bignum for any processor (`-DSG_NO_HARDWARE`; ARM64 has one form), and on both, as on a processor of
/// another kind, HACL\*'s C (`-DSG_NO_ASSEMBLY`). The vectors of RFC 8032 and of Wycheproof are among the cases,
/// and the keys a file holds.
#[test]
fn compiled_with_the_other_forms_of_ed25519() {
    let cases: Vec<PathBuf> = ["ok_ed25519", "ok_ed25519_wycheproof", "ok_key_files", "ok_key_files_refused"].iter().map(|stem| library_root().join("crypto").join(format!("{stem}.sg"))).collect();
    compiled_with("SG_NO_HARDWARE", &cases, "ed25519-no-hardware");
    compiled_with("SG_NO_ASSEMBLY", &cases, "ed25519-no-assembly");
}

/// X25519 in the forms the processor of the test does not run by itself (choice 4434): on x86-64 the form of
/// s2n-bignum for any processor, where a public value comes of the function for any point and of no table
/// (`-DSG_NO_HARDWARE`; ARM64 has one form), and on both, as on a processor of another kind, HACL\*'s C
/// (`-DSG_NO_ASSEMBLY`). The vectors of RFC 7748 and of Wycheproof are among the cases.
#[test]
fn compiled_with_the_other_forms_of_x25519() {
    let cases: Vec<PathBuf> = ["ok_x25519", "ok_x25519_wycheproof"].iter().map(|stem| library_root().join("crypto").join(format!("{stem}.sg"))).collect();
    compiled_with("SG_NO_HARDWARE", &cases, "x25519-no-hardware");
    compiled_with("SG_NO_ASSEMBLY", &cases, "x25519-no-assembly");
}

/// AES-GCM in every form a processor may run, each held to what OpenSSL seals, over a text of every length up to
/// 1,100 bytes and over longer ones, and to the vectors of Wycheproof: what the processor of the test runs by itself
/// first, and the code of `std` without its instructions last (`-DSG_NO_HARDWARE`), whose vectors
/// `compiled_without_the_instructions` runs.
///
/// Between them on ARM64 (choice 4422): the machine code of s2n-bignum that takes four blocks together
/// (`-DSG_NO_SHA3`), where the first takes eight if the processor has what it asks for, and the runtime's functions
/// over the instructions of AES alone (`-DSG_NO_ASSEMBLY`). On x86-64 (choice 4423): HACL\*'s proven code alone
/// (`-DSG_NO_VAES`), BoringSSL's over registers of 32 bytes (`-DSG_NO_AVX512`), and what the processor runs with the
/// short texts given to BoringSSL's too (`-DSG_AES_WIDE_FROM=0`); on a processor without VAES all are the first.
///
/// The machine code of each runs a second time with every text in the place it is written to, as TLS has its records
/// (`-DSG_SEALED_IN_PLACE`, choice 4425).
#[test]
fn compiled_with_the_other_forms_of_aes_gcm() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lengths = root.join("tests/arithmetic/aes_gcm.sg");
    compiled_with("", std::slice::from_ref(&lengths), "aes-gcm");
    compiled_with("SG_NO_HARDWARE", std::slice::from_ref(&lengths), "aes-gcm-no-hardware");
    compiled_with("SG_SEALED_IN_PLACE", std::slice::from_ref(&lengths), "aes-gcm-in-place");
    let mut cases: Vec<PathBuf> = ["ok_aes_gcm", "ok_aes_gcm_wycheproof"].iter().map(|stem| library_root().join("crypto").join(format!("{stem}.sg"))).collect();
    cases.push(lengths.clone());
    let forms: &[(&str, &str)] = match std::env::consts::ARCH {
        "aarch64" => &[("SG_NO_SHA3", "aes-gcm-no-sha3"), ("SG_NO_ASSEMBLY", "aes-gcm-no-assembly")],
        "x86_64" => &[("SG_NO_VAES", "aes-gcm-no-vaes"), ("SG_NO_AVX512", "aes-gcm-no-avx512"), ("SG_AES_WIDE_FROM=0", "aes-gcm-wide")],
        _ => &[],
    };
    for (define, folder) in forms {
        compiled_with(define, &cases, folder);
        if *define != "SG_NO_ASSEMBLY" {
            compiled_with(&format!("{define} SG_SEALED_IN_PLACE"), std::slice::from_ref(&lengths), &format!("{folder}-in-place"));
        }
    }
}

/// ChaCha20-Poly1305 in every form a processor may run (choice 4424), each held to what OpenSSL seals over a text of
/// every length up to 1,100 bytes and over longer ones, and to the vectors of the RFC and of Wycheproof: as the processor
/// of the test runs it, with every text given to the code over registers of 32 bytes (`-DSG_CHACHA20_WIDE_FROM=0`), and
/// with the portable code alone (`-DSG_NO_HARDWARE`). On an x86-64 processor without AVX2 all are the last. The last two
/// run again with every text in the place it is written to, as TLS has its records (`-DSG_SEALED_IN_PLACE`, choice 4425).
#[test]
fn compiled_with_the_other_forms_of_chacha20poly1305() {
    let lengths = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/arithmetic/chacha20poly1305.sg");
    compiled_with("", std::slice::from_ref(&lengths), "chacha20");
    let mut cases: Vec<PathBuf> = ["ok_chacha20poly1305", "ok_chacha20poly1305_wycheproof"].iter().map(|stem| library_root().join("crypto").join(format!("{stem}.sg"))).collect();
    cases.push(lengths.clone());
    for (define, folder) in [("SG_CHACHA20_WIDE_FROM=0", "chacha20-wide"), ("SG_NO_HARDWARE", "chacha20-no-hardware")] {
        compiled_with(define, &cases, folder);
        compiled_with(&format!("{define} SG_SEALED_IN_PLACE"), std::slice::from_ref(&lengths), &format!("{folder}-in-place"));
    }
}

/// The random bytes of the system taken from the vDSO of Linux by the runtime itself (choice 4346),
/// which it leaves to glibc from 2.41 on: `-DSG_OWN_RANDOM` has it do so whatever the C library, so
/// that this code is run on every Linux. Elsewhere the flag changes nothing.
#[test]
fn compiled_with_random_bytes_of_its_own() {
    let cases: Vec<PathBuf> = ["ok_random_many_tasks", "ok_random_secure", "ok_uuid"].iter().map(|stem| Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases").join(format!("{stem}.sg"))).collect();
    compiled_with("SG_OWN_RANDOM", &cases, "own-random");
}

/// What a sort does with items its quicksort does not come to an end with (`sg_sort_heap`, `sg_sort_slow`), which no
/// ordinary list has it do: with `-DSG_SORT_SLOWLY` the quicksort gives up at once.
#[test]
fn compiled_with_no_quicksort() {
    compiled_with("SG_SORT_SLOWLY", &[Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/ok_sort_alike.sg")], "no-quicksort");
}

/// A sort asks one thing of two items, whether the first goes before the second, and its function tells that alone
/// (choice 4548): of two integers `x < y`, which GCC makes one comparison of where an order asked whether it is below
/// zero stayed three; of two texts, and of two items a function of the program puts in order, whether that order is
/// below zero.
#[test]
fn a_sort_asks_whether_an_item_goes_before() {
    const PROGRAM: &str = "int byLength(read string a, read string b) {\n    return a.length().compare(b.length())\n}\n\n\
        void main() {\n    var numbers = List<long> { 3, 1, 2 }\n    numbers.sort()\n    var names = List<string> { \"pear\", \"fig\", \"apple\" }\n    \
        names.sort()\n    names.sortBy(byLength)\n    print(numbers[0])\n    print(names[0])\n}\n";
    let c = sg::emit_c(PROGRAM, "sort-asks.sg", false).unwrap();
    for helper in [
        "static bool sg_before_long(const void* a, const void* b, const void* by) { (void)by; return *(const int64_t*)a < *(const int64_t*)b; }",
        "static bool sg_before_string(const void* a, const void* b, const void* by) { (void)by; return sg_cmp(sg_view((const sg_string*)a), sg_view((const sg_string*)b)) < 0; }",
        "static bool sg_by_byLength_string(const void* a, const void* b, const void* by) { (void)by; return f_byLength(sg_view((const sg_string*)(a)), sg_view((const sg_string*)(b))) < 0; }",
    ] {
        assert!(c.contains(helper), "the C of the program does not hold: {helper}");
    }
}

/// A loop of a release build whose body only adds to sums of integers is marked for GCC (`SG_SUM_LOOP`), which then
/// writes it several times over with a sum for each copy, as Clang does by itself: the walk over a list and the range
/// up to a count the program works out. None is marked whose count of rounds is written, whose body chooses, calls
/// or adds up fractions, which GCC may not add in another order; and none in a debug build, which tests every sum.
#[test]
fn a_loop_that_adds_up_is_marked_for_gcc() {
    const PROGRAM: &str = "long walked(read List<long> items, long round) {\n\
            long sum = 0\n\
            for item in read items {\n\
                sum += item ^ round\n\
            }\n\
            return sum\n\
        }\n\
        \n\
        long counted(read List<long> items) {\n\
            long sum = 0\n\
            for i in 0..items.length() {\n\
                sum += items[i]\n\
            }\n\
            return sum\n\
        }\n\
        \n\
        long written(read List<long> items) {\n\
            long sum = 0\n\
            for i in 0..8 {\n\
                sum += items[i]\n\
            }\n\
            return sum\n\
        }\n\
        \n\
        long chosen(read List<long> items) {\n\
            long sum = 0\n\
            for item in read items {\n\
                if item > 2 {\n\
                    sum += item\n\
                }\n\
            }\n\
            return sum\n\
        }\n\
        \n\
        long called(read List<long> items) {\n\
            long sum = 0\n\
            for item in read items {\n\
                sum += item.abs()\n\
            }\n\
            return sum\n\
        }\n\
        \n\
        double halves(read List<double> items) {\n\
            double sum = 0.0\n\
            for item in read items {\n\
                sum += item\n\
            }\n\
            return sum\n\
        }\n\
        \n\
        void main() {\n\
            var items = List<long>()\n\
            for i in 0..8 {\n\
                items.add(i)\n\
            }\n\
            var parts = List<double> { 0.5, 1.5 }\n\
            print(walked(items, 3) + counted(items) + written(items) + chosen(items) + called(items))\n\
            print(halves(parts))\n\
        }\n";
    let marked = |code: &str| -> Vec<String> {
        let lines: Vec<&str> = code.lines().filter(|line| !line.starts_with("#line")).collect();
        lines.windows(2).filter(|pair| pair[0].trim() == "SG_SUM_LOOP").map(|pair| pair[1].trim().to_string()).collect()
    };
    let release = sg::emit_c(PROGRAM, "sums.sg", false).unwrap();
    assert_eq!(marked(&release), ["for (; sg_t2 < sg_t1->len; sg_t2++) {", "for (; sg_t1 < sg_t2; sg_t1++) {"], "the loops of `walked` and of `counted`, and no other");
    assert!(release.contains("#define SG_SUM_LOOP _Pragma(\"GCC unroll 4\")\n#else\n#define SG_SUM_LOOP\n#endif"), "the mark is an order to GCC alone");
    assert!(marked(&sg::emit_c(PROGRAM, "sums.sg", true).unwrap()).is_empty(), "a debug build marks none");
}

/// The items of a list that own nothing are copied at once where they are more than a few bytes, behind the test that
/// there are any, and so are those of a list a map keeps as a key (choice 4628), in a debug build too; items that own
/// something, or whose type wrote its `clone`, are copied one by one.
#[test]
fn a_list_of_plain_items_is_copied_at_once() {
    const PROGRAM: &str = "struct Reading : ICopyable {\n\
            byte kind\n\
            double[3] at\n\
        }\n\
        struct Copied : IClonable {\n\
            int times\n\
            Copied clone(read this) {\n\
                return Copied { times = this.times + 1 }\n\
            }\n\
        }\n\
        void main() {\n\
            print(List<int> { 1, 2 }.clone().length())\n\
            print(List<Reading>().clone().length())\n\
            print(List<Copied>().clone().length())\n\
            print(List<string>().clone().length())\n\
            print(List<List<long>>().clone().length())\n\
            var seen = HashMap<List<char>, int>()\n\
            var times = seen.getOrAdd(List<char> { 'a' }, 0)\n\
            times += 1\n\
        }\n";
    for checked in [false, true] {
        let code = sg::emit_c(PROGRAM, "copies.sg", checked).unwrap();
        let mut copies: Vec<(&str, bool)> = code
            .lines()
            .filter(|line| line.starts_with("static sg_L_") && line.contains(" sg_copy_") && line.ends_with('}'))
            .map(|line| (line.split(['(', ' ']).find(|word| word.starts_with("sg_copy_")).unwrap(), line.contains("if (a->len > 0) {") && line.contains(" else memcpy(out.ptr, a->ptr, (size_t)a->len * sizeof *out.ptr);")))
            .collect();
        copies.sort_unstable();
        assert_eq!(copies.iter().filter(|(_, whole)| *whole).count(), 3, "{copies:?}");
        assert_eq!(copies.len(), 6, "{copies:?}");
        assert!(code.contains(" else memcpy(copy.ptr, key.ptr, (size_t)key.len * sizeof *copy.ptr);"));
    }
}

/// The copy of a map or a set has the slots of the table as they lie, and the entries copied at once where they own nothing
/// (choice 4629); one whose keys' type writes its own `clone` is filled entry by entry.
#[test]
fn a_table_is_copied_as_it_lies() {
    const PROGRAM: &str = "struct Spot : ICopyable, IEquatable, IHashable {\n\
            int x\n\
        }\n\
        struct Turned : IEquatable, IHashable, IClonable {\n\
            int at\n\
            Turned clone(read this) {\n\
                return Turned { at = this.at + 1 }\n\
            }\n\
        }\n\
        void main() {\n\
            print(HashMap<long, double>().clone().length())\n\
            print(HashMap<Spot, int?>().clone().length())\n\
            print(HashSet<Spot>().clone().length())\n\
            print(HashSet<Turned>().clone().length())\n\
            print(HashMap<int, Turned>().clone().length())\n\
            print(HashSet<string>().clone().length())\n\
            print(HashMap<int, List<int>>().clone().length())\n\
        }\n";
    for checked in [false, true] {
        let code = sg::emit_c(PROGRAM, "copies.sg", checked).unwrap();
        let copies: Vec<&str> = code.lines().filter(|line| line.starts_with("static sg_") && line.contains(" out.sip = a->sip;") && line.ends_with('}')).collect();
        let with = |part: &str| copies.iter().filter(|line| line.contains(part)).count();
        assert_eq!(copies.len(), 7, "{copies:?}");
        assert_eq!((with("(void)sg_add_"), with("sg_put_")), (1, 0), "{copies:?}");
        assert_eq!(with("sg_slots_copied("), 6, "{copies:?}");
        assert_eq!(with(" else memcpy(out.entries, a->entries, "), 3, "{copies:?}");
    }
}

/// A copy that calls a `clone` of the program is held while it is made, where a `TaskGroup` unwinds the panic of one
/// (choice 4630); any other is written as in a program without a group, and in such a program each is.
#[test]
fn a_copy_that_may_panic_is_held() {
    let program = |main: &str| {
        format!(
            "struct Guest : IClonable {{\n\
                string name\n\
                Guest clone(read this) {{\n\
                    return Guest {{ name = this.name.clone() }}\n\
                }}\n\
            }}\n\
            struct Pair : IClonable {{\n\
                string first\n\
                Guest second\n\
            }}\n\
            struct Texts : IClonable {{\n\
                string first\n\
                string second\n\
            }}\n\
            union Party : IClonable {{\n\
                One(Guest guest)\n\
                Two(Guest first, Guest second)\n\
            }}\n\
            struct Room : IClonable {{\n\
                Guest[2] guests\n\
                string[2] names\n\
            }}\n\
            void copies() {{\n\
                print(List<Guest>().clone().length())\n\
                print(List<Pair>().clone().length())\n\
                print(List<Texts>().clone().length())\n\
                print(List<Party>().clone().length())\n\
                print(List<Room>().clone().length())\n\
                print(List<string>().clone().length())\n\
            }}\n\
            {main}"
        )
    };
    let copies = |main: &str, checked: bool| -> Vec<String> {
        let code = sg::emit_c(&program(main), "held.sg", checked).unwrap();
        code.lines().filter(|line| line.starts_with("static ") && line.contains(" sg_copy_") && line.ends_with('}')).map(str::to_string).collect()
    };
    let held = |line: &String| line.contains("SG_OWNED(") || line.contains("SG_REST(");
    for checked in [false, true] {
        let alone = copies("void main() {\n copies()\n }\n", checked);
        assert!(!alone.iter().any(held), "{alone:?}");
        let grouped = copies("async void main() {\n copies()\n var group = TaskGroup()\n await group.whenAll()\n }\n", checked);
        assert_eq!(alone.len(), grouped.len());
        // The lists of guests, pairs, parties and rooms, the pair, the party of two, and the guests of a room.
        let count = if sg::emit_c::PANIC_ISOLATES { 7 } else { 0 };
        assert_eq!(grouped.iter().filter(|line| held(line)).count(), count, "{grouped:?}");
        assert_eq!(grouped.iter().filter(|line| !alone.contains(line)).count(), count, "{grouped:?}");
    }
}

/// An `if` of a release build that only counts, in a loop that does not read the count, adds its number or 0 and leaves
/// no branch (choice 4604). One the loop reads keeps its branch, a place that moves on above all: the next round would
/// wait for the comparison of this one. So do a condition of two parts, whose second the branch spares, a value that is
/// no number written there, an `else`, a fraction, and an `if` in no loop; and all of them in a debug build, which tests
/// the sum.
#[test]
fn an_if_that_only_counts_has_no_branch() {
    const PROGRAM: &str = "void main() {\n\
            var text = \"a b  c\"\n\
            nint at = 0\n\
            int spaces = 0\n\
            int down = 0\n\
            int bytes = 0\n\
            int others = 0\n\
            int both = 0\n\
            double part = 0.0\n\
            while at < text.length() {\n\
                if text[at] == ' ' {\n\
                    spaces += 1\n\
                }\n\
                if text[at] > 'a' {\n\
                    down -= 2\n\
                }\n\
                if text[at] == 'b' {\n\
                    bytes += (int)text[at]\n\
                }\n\
                if text[at] > 'a' && text[at] % 7 == 1 {\n\
                    both += 1\n\
                }\n\
                if text[at] == 'c' {\n\
                    others += 1\n\
                } else {\n\
                    others += 3\n\
                }\n\
                if text[at] != 'z' {\n\
                    part += 1.0\n\
                }\n\
                if text[at] != 'y' {\n\
                    at += 1\n\
                }\n\
            }\n\
            if at == 6 {\n\
                spaces += 1\n\
            }\n\
            print($\"{at} {spaces} {down} {bytes} {others} {both} {part}\")\n\
        }\n";
    let chosen = |code: &str| code.lines().filter(|line| line.contains(" ? ") && line.trim_end().ends_with(" : 0);")).map(|line| line.trim().split(" = ").next().unwrap().to_string()).collect::<Vec<_>>();
    let main = |code: &str| {
        let from = &code[code.find("void f_main(void) {").expect("the function of `main`")..];
        from[..from.find("\n}\n").expect("its end")].to_string()
    };
    let release = main(&sg::emit_c(PROGRAM, "counts.sg", false).unwrap());
    assert_eq!(chosen(&release), ["v_spaces_1", "v_down_1"], "the two that only count, and no other");
    assert!(chosen(&main(&sg::emit_c(PROGRAM, "counts.sg", true).unwrap())).is_empty(), "a debug build keeps every branch");
}

/// The digits of a `double` as every other processor finds them, by `sg_dragon` alone, which on these is asked only for
/// what `sg_near_digits` leaves (choice 4380).
#[test]
fn compiled_with_digits_by_dragon() {
    compiled_with("SG_FLOATS_BY_DRAGON", &[Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/ok_double_digits.sg")], "digits-by-dragon");
}

/// The turns in which tasks start programs, two at a time (choices 4416 and 4547), are all given up when a
/// program ends, however its tasks went on: one that could not start its program, one that panicked with the
/// turn under a group, one whose token was cancelled as it waited in the line. One turn that was kept shows in
/// nothing a program writes, which goes on with the other; built with `-DSG_TURNS_HELD` the runtime looks at
/// the end and tells of one.
#[test]
fn compiled_with_the_turns_looked_at() {
    let cases: Vec<PathBuf> = ["ok_process_turns", "panic_task_group_process_turn", "ok_process_leaves_caller"].iter().map(|stem| Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases").join(format!("{stem}.sg"))).collect();
    compiled_with("SG_TURNS_HELD", &cases, "turns-held");
}

/// The ring of io_uring may wake a task for a socket of C that has nothing for it (choice 4672): the kernel puts a byte
/// into a socket before it tells whoever waits there, and one read in between is told of to the next wait. That comes once
/// in some hundred million waits; built with the pauses, every wait to read is woken so at once, and has to go on waiting.
#[test]
fn compiled_with_a_ring_that_wakes_in_vain() {
    compiled_with("SG_PAUSE_WAKES", &[library_root().join("net/ok_net_socket_wait.sg")], "wakes-in-vain");
}

/// On Linux a connection has the options of TCP from its listener (choice 4676), but not on every system that runs programs
/// of Linux. Built so that the listener has none of them, each connection has to be told itself.
#[test]
fn compiled_with_a_listener_that_hands_nothing_on() {
    compiled_with("SG_TOLD_EACH", &[library_root().join("http/ok_http_server_keep_alive.sg")], "told-each");
}

/// Builds each of `cases` with `-D` and `define`, words the runtime they carry looks for (none where it is empty), and
/// holds what it writes to its `.out` file, alone and under the sanitizers.
fn compiled_with(define: &str, cases: &[PathBuf], folder: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join(format!("compiled-{folder}"));
    std::fs::create_dir_all(&work).unwrap();
    let sanitizers = std::env::var_os("SG_NO_SANITIZERS").is_none();
    // (the program, under the sanitizers)
    let mut builds = Vec::new();
    for case in cases {
        let stem = case.file_stem().unwrap().to_string_lossy().into_owned();
        let sources = if in_library(case) { sg::load(case, false).unwrap() } else { sg::Sources::single(&std::fs::read_to_string(case).unwrap(), &format!("{stem}.sg")) };
        let code = sg::emit_c_sources(&sources, true).unwrap_or_else(|_| panic!("{stem}.sg is not compiled"));
        for word in define.split(' ') {
            assert!(code.contains(word.split('=').next().unwrap_or("")), "{stem}.sg has nothing that looks at `{word}`: built with it, it tests what the others test");
        }
        std::fs::write(work.join(format!("{stem}.c")), &code).unwrap();
        builds.push((case, false));
        if sanitizers {
            builds.push((case, true));
        }
    }
    let failures: Vec<String> = in_parallel(&builds, |&(case, sanitized)| {
        let stem = case.file_stem().unwrap().to_string_lossy().into_owned();
        let expected = std::fs::read_to_string(golden_of(&case.with_extension("out"))).unwrap();
        let c_file = work.join(format!("{stem}.c"));
        let code = std::fs::read_to_string(&c_file).unwrap();
        let label = format!("{stem}{}", if sanitized { "-san" } else { "" });
        let binary = program_at(&work, &label);
        let mut cc = c_command();
        cc.args(["-std=c11", if sanitized { address_level(&code) } else { "-O1" }, if sanitized { SANITIZED_DEBUG } else { "-g" }, "-ffp-contract=off"]);
        cc.args(define.split(' ').filter(|word| !word.is_empty()).map(|word| format!("-D{word}")));
        if sanitized {
            cc.args(sanitizer_flags(&work));
        } else {
            cc.args(warnings(&stem));
        }
        let built = cc.arg("-o").arg(&binary).args(c_input(&c_file)).args(libraries_of(&code, &binary)).args(system_libs(&work)).output().unwrap();
        if !built.status.success() {
            return Some(format!("--- {label}: the C compiler rejected it\n{}", String::from_utf8_lossy(&built.stderr)));
        }
        let mut child = std::process::Command::new(&binary)
            .env("ASAN_OPTIONS", "detect_leaks=0")
            .env("PATH", tool_path())
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdin = child.stdin.take().unwrap();
        let input = std::fs::read(case.with_extension("in")).unwrap_or_default();
        let feeding = std::thread::spawn(move || {
            use std::io::Write;
            let _ = stdin.write_all(&input);
        });
        let run = wait_within(child, &label);
        feeding.join().unwrap();
        let actual = format!("{}{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr), exit_line(run.status.code()));
        (!same_output(&actual, &expected)).then(|| format!("--- {label}\nexpected:\n{expected}\nactual:\n{actual}"))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{} program(s) differ with `-D{define}`:\n{}", failures.len(), failures.join("\n"));
}

/// The test command on compiled code. Every program of tests is built into the program that
/// runs its `test` blocks, each in a process of its own, and what that program writes is
/// compared with what the test command of the interpreter writes: the same `.out` files. It
/// is run again under the sanitizers, and every test that passes is run once more on its own
/// (`--only N`) to see that it left no memory behind; a test that fails stops where it is and
/// frees nothing.
#[test]
fn compiled_tests() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-tests");
    std::fs::create_dir_all(&work).unwrap();
    // (what is tested, the expected output, the folder left out of the paths)
    let mut programs: Vec<(PathBuf, PathBuf, String)> = Vec::new();
    for dir in ["examples", "tests/cases"] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(root.join(dir)).unwrap().map(|entry| entry.unwrap().path()).collect();
        files.sort();
        for path in files {
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name.starts_with("tests_") && name.ends_with(".sg") {
                programs.push((path.clone(), path.with_extension("out"), String::new()));
            }
        }
    }
    let mut folders: Vec<PathBuf> = std::fs::read_dir(root.join("tests/modules")).unwrap().map(|entry| entry.unwrap().path()).collect();
    folders.push(root.join("examples/shop"));
    folders.push(root.join("examples/zlib"));
    folders.push(root.join("examples/sqlite"));
    folders.push(root.join("examples/sql"));
    folders.push(root.join("examples/curl"));
    folders.push(root.join("examples/headers"));
    folders.push(root.join("examples/shutdown"));
    folders.push(root.join("examples/queue"));
    folders.push(root.join("examples/calclib"));
    folders.push(root.join("examples/bare/log"));
    folders.sort();
    for path in folders {
        if path.join("tests.out").exists() {
            programs.push((path.clone(), path.join("tests.out"), format!("{}/", path.parent().unwrap().display())));
        }
    }

    let sanitizers = std::env::var_os("SG_NO_SANITIZERS").is_none();
    if sanitizers && !cfg!(windows) {
        leak_check_sees_a_leak(&work);
    } else if sanitizers {
        eprintln!("leaks of the compiled tests: looked at by the count of blocks of each debug build (LeakSanitizer is not on Windows)");
    } else {
        eprintln!("SG_NO_SANITIZERS is set: the compiled tests were NOT run under the sanitizers and NOT looked at for leaks");
    }
    // For each program: what differs, whether it was compiled, and how many of its tests were
    // looked at on their own.
    let done = in_parallel(&programs, |(path, golden, within)| {
        let (mut failures, mut alone) = (Vec::new(), 0);
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let mut sources = match path.is_dir() {
            true => sg::load(path, true).unwrap(),
            false => sg::Sources::single(&std::fs::read_to_string(path).unwrap(), &name),
        };
        sources.static_program = statically();
        // A program the checker rejects (its `.out` is that error), or one of `NOT_COMPILED`.
        let code = match sg::emit_c_tests(&sources, true) {
            Ok(code) => code,
            Err(told) => {
                failures.extend(not_compiled(&name, &sources, true, &told).err());
                return (failures, false, alone);
            }
        };
        failures.extend(compiled_after_all(&name));
        if not_static(&name, &sources, &code, true) {
            return (failures, false, alone);
        }
        let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
        let (c_file, plain, checked) = (work.join(format!("{stem}.c")), program_at(&work, &stem), program_at(&work, &format!("{stem}-san")));
        std::fs::write(&c_file, &code).unwrap();
        // The plain build is held to the warnings (see `warnings`) and compiled in units, as `sg
        // test --compiled` does it; the one under the sanitizers is the same C.
        let plain_flags: Vec<String> = ["-O1", "-g"].iter().map(|flag| flag.to_string()).chain(warnings(&stem)).collect();
        let mut builds = vec![(&plain, plain_flags)];
        if sanitizers {
            builds.push((&checked, [address_level(&code), SANITIZED_DEBUG].iter().map(|flag| flag.to_string()).chain(sanitizer_flags(&work)).collect()));
        }
        let mut rejected = false;
        for (binary, flags) in &builds {
            let mut cc = c_command();
            cc.args(["-std=c11", "-ffp-contract=off"]).args(flags).arg("-o").arg(binary).args(c_input(&c_file)).args(libraries_of(&code, binary)).args(system_libs(&work));
            let mut cc = ready(cc, &code);
            let cc = match *binary == &plain {
                true => held_to_the_warnings(&cc, &c_file, &name).and_then(|()| in_units(&cc, &c_file, &code, &name, false)),
                false => Ok(cc.output().unwrap()),
            };
            let cc = match cc {
                Ok(cc) => cc,
                Err(failure) => {
                    failures.push(failure);
                    rejected = true;
                    continue;
                }
            };
            if !cc.status.success() {
                failures.push(format!("--- {name}: the C compiler rejected it ({})\n{}", flags.join(" "), String::from_utf8_lossy(&cc.stderr)));
                rejected = true;
            }
        }
        if rejected {
            return (failures, false, alone);
        }
        let expected = std::fs::read_to_string(golden_of(golden)).unwrap_or_default();
        for (binary, _) in &builds {
            // A test that panics ends its process with what it held: nothing is unwound, so
            // whether Linux's address sanitizer finds a block at the end is up to where the C
            // compiler left the pointer (a value moved into a call that always panics is in no
            // frame), and its report would be added under the `FAIL` line. The look at the end
            // of a run is off here, as in `compiled`; the tests that pass are looked at below.
            let turn = turn_of(&name);
            let run = output_within(std::process::Command::new(binary).env("ASAN_OPTIONS", "detect_leaks=0"), &name);
            drop(turn);
            let actual = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
            let actual = with_slashes(&actual);
            let actual = under_tests(&if within.is_empty() { actual } else { actual.replace(within.as_str(), "").replace(&within.replace('\\', "/"), "") });
            if !same_output(&actual, &expected) {
                let which = if *binary == &checked { ", under the sanitizers" } else { "" };
                failures.push(format!("--- {name}{which}\nexpected:\n{expected}\nactual:\n{actual}"));
            }
            // The exit code says whether every test passed, as the last line does.
            if run.status.success() != expected.trim_end().ends_with("passed") {
                failures.push(format!("--- {name}: the exit code is {:?}, and the report ends with: {}", run.status.code(), expected.lines().last().unwrap_or_default()));
            }
        }

        // Each test on its own: the ones that pass must have freed everything.
        if sanitizers {
            for number in 0.. {
                let only = number.to_string();
                let run = output_within(std::process::Command::new(&plain).args(["--only", &only]), &name);
                match run.status.code() {
                    // There is no test of this number: all of them were looked at. The program says
                    // so and ends with 2 (choice 2233; before, 3 and nothing said); a test that
                    // itself ends with 2 is told apart by the message.
                    Some(2) if String::from_utf8_lossy(&run.stderr).contains("error: `--only` ") => break,
                    // On Windows the count of blocks of the debug build looked, and would have
                    // said so and ended with 1.
                    Some(0) if cfg!(windows) => alone += 1,
                    Some(0) => {
                        if let Some(report) = left_behind(&plain, &checked, &["--only", &only], Path::new("")) {
                            failures.push(format!("--- {name}, test {number}: memory was left behind\n{report}"));
                        }
                        alone += 1;
                    }
                    _ => {}
                }
            }
        }
        (failures, true, alone)
    });
    let (mut failures, mut compiled, mut alone) = (Vec::new(), 0, 0);
    for (differ, built, looked_at) in done {
        failures.extend(differ);
        compiled += usize::from(built);
        alone += looked_at;
    }
    assert!(failures.is_empty(), "{} compiled test program(s) differ:\n{}", failures.len(), failures.join("\n"));
    assert!(compiled >= 4, "only {compiled} programs of tests were compiled: the back end skips too much");
    assert!(!sanitizers || alone >= 8, "only {alone} tests were looked at for leaks");
    eprintln!("{compiled} of {} programs of tests compiled through C and reported the same; {alone} passing tests left no memory behind", programs.len());
}

/// A program is looked for by its name only in the folders of `PATH` that start with `/`: with
/// `.`, an empty part and a relative folder in `PATH`, a file of the folder the program works in
/// is not run by its name alone, in the interpreter and in compiled code. Our own `PATH` cannot be
/// changed inside the golden tests, so the program runs as a process of its own here.
/// A function C calls cannot be unwound through C: a panic in it ends the process, in the
/// interpreter as in compiled code. And the interpreter runs such a function only on a thread
/// that is in a call of C; compiled code runs it on any thread.
#[test]
fn callbacks_end_the_process() {
    const PANICS: &str = r#"
extern {
    void qsort(raw void base, nuint count, nuint size, CFunc<raw void, raw void, int> compare)
}

export int compareInts(raw void a, raw void b) {
    panic("compared")
}

void main() {
    var items = Memory.allocate<int>(2)
    print("before")
    unsafe qsort((raw void)items, 2, 4, compareInts)
    print("after")
}
"#;
    const THREAD_SG: &str = r#"
extern "./native.c" {
    int onThread()
}

export void calledBack(int n) {
    print($"called back with {n}")
}

void main() {
    print(unsafe onThread())
}
"#;
    const THREAD_C: &str = r#"
#include <stddef.h>
#include <stdint.h>
#ifdef _WIN32
#include <windows.h>

static DWORD WINAPI run(void* arg) {
    (void)arg;
    calledBack(7);
    return 0;
}

static int32_t onThread(void) {
    HANDLE thread = CreateThread(NULL, 0, run, NULL, 0, NULL);
    if (!thread) return -1;
    WaitForSingleObject(thread, INFINITE);
    CloseHandle(thread);
    return 0;
}
#else
#include <pthread.h>

static void* run(void* arg) {
    (void)arg;
    calledBack(7);
    return NULL;
}

static int32_t onThread(void) {
    pthread_t thread;
    if (pthread_create(&thread, NULL, run, NULL) != 0) return -1;
    pthread_join(thread, NULL);
    return 0;
}
#endif
"#;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("callbacks-end");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(work.join("panics")).unwrap();
    std::fs::create_dir_all(work.join("thread")).unwrap();
    std::fs::write(work.join("panics/main.sg"), PANICS).unwrap();
    std::fs::write(work.join("thread/main.sg"), THREAD_SG).unwrap();
    std::fs::write(work.join("thread/native.c"), THREAD_C).unwrap();
    let run = |dir: &str| std::process::Command::new(env!("CARGO_BIN_EXE_sg")).arg("main.sg").current_dir(work.join(dir)).output().unwrap();

    let panicked = run("panics");
    assert_eq!(String::from_utf8_lossy(&panicked.stdout), "before\n");
    let said = String::from_utf8_lossy(&panicked.stderr);
    assert!(said.starts_with("panic: compared\n") && said.contains("main.sg:7:5"), "interpreter: {said}");
    assert_eq!(panicked.status.code(), Some(1));

    let elsewhere = run("thread");
    assert_eq!(String::from_utf8_lossy(&elsewhere.stdout), "");
    let said = String::from_utf8_lossy(&elsewhere.stderr);
    assert!(said.starts_with("error: C called `calledBack` on a thread where the interpreter is in no call of C\n"), "interpreter: {said}");
    assert_eq!(elsewhere.status.code(), Some(1));

    for (dir, stdout, code) in [("panics", "before\n", Some(1)), ("thread", "called back with 7\n0\n", Some(0))] {
        let sources = sg::load(&work.join(dir), false).unwrap();
        let (c_file, binary) = (work.join(dir).join("out.c"), program_at(&work.join(dir), "out"));
        std::fs::write(&c_file, sg::emit_c_sources(&sources, true).unwrap()).unwrap();
        let cc = c_command().args(["-std=c11", "-O1"]).args(warnings("")).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(cc.status.success(), "the C compiler rejected {dir}:\n{}", String::from_utf8_lossy(&cc.stderr));
        let ran = std::process::Command::new(&binary).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&ran.stdout), stdout, "compiled {dir}: {}", String::from_utf8_lossy(&ran.stderr));
        assert_eq!(ran.status.code(), code, "compiled {dir}: {}", String::from_utf8_lossy(&ran.stderr));
        if dir == "panics" {
            assert!(String::from_utf8_lossy(&ran.stderr).starts_with("panic: compared\n"), "compiled: {}", String::from_utf8_lossy(&ran.stderr));
        }
    }
}

#[test]
fn process_path_lookup() {
    #[cfg(unix)]
    process_path_lookup_here();
    #[cfg(windows)]
    process_path_lookup_windows();
}

/// The same on Windows, with what Windows adds (choices 1032 to 1034): a name without an extension
/// is looked for as `name.exe`; `.`, an empty part, a relative folder and a folder of the drive
/// the program works in (`\bin`) are not looked in; a quoted folder is; a batch file runs only
/// when named with its extension, through `cmd.exe`, its arguments escaped (`%` is not a variable,
/// a quote stays in its argument), and an argument with a line break is `InvalidInput`; a code
/// with its highest bit set is written in hex.
#[cfg(windows)]
fn process_path_lookup_windows() {
    const PROGRAM: &str = r#"
void show(read string what, Result<string, ProcessError> done) {
    match done {
        Ok(text) => print($"{what}: {text.trim().replaceAll("\r\n", " | ")}")
        Error(cause) => print($"{what}: {cause}")
    }
}

Command says(read string program, read string word) {
    var command = Command(program)
    command.arg($"out={word}".toString())
    return command
}

void main() {
    show("found", says("found", "found").output())
    show("with its extension", says("found.exe", "found").output())
    show("quoted folder", says("quoted", "quoted").output())
    show("here", says("here", "here").output())
    show("relative", says("relative", "relative").output())
    show("rooted", says("rooted", "rooted").output())
    show("with a slash", says(".\\here", "here").output())
    var batch = Command("hello.bat")
    batch.args(List<string> { "a b", "50%PATH%", "say \"hi\"", "" })
    show("batch", batch.output())
    show("batch without its extension", Command("hello").output())
    var broken = Command("hello.cmd")
    broken.arg("two\nlines")
    show("a line break", broken.output())
    show("crash code", Command("crash.bat").output())
}
"#;
    const EXPECTED: &str = "found: found\nwith its extension: found\nquoted folder: quoted\nhere: here: not found\nrelative: relative: not found\nrooted: rooted: not found\nwith a slash: here\n\
                            batch: [a b] [50%PATH%] [say \"\"hi\"\"] []\nbatch without its extension: hello: not found\na line break: invalid input\n\
                            crash code: the program exited with code 0xC0000005\n";
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("process-path");
    let _ = std::fs::remove_dir_all(&work);
    for folder in ["bin", "ok", "with;semicolon", "rooted"] {
        std::fs::create_dir_all(work.join(folder)).unwrap();
    }
    // `sg-test-tool` under each name: it says the word it is given.
    let tool = std::env::split_paths(&tool_path()).next().unwrap().join("sg-test-tool.exe");
    for path in ["here.exe", "bin/relative.exe", "ok/found.exe", "with;semicolon/quoted.exe", "rooted/rooted.exe"] {
        std::fs::copy(&tool, work.join(path)).unwrap();
    }
    std::fs::write(work.join("ok/hello.bat"), "@echo [%~1] [%~2] [%~3] [%~4]\r\n").unwrap();
    std::fs::copy(work.join("ok/hello.bat"), work.join("ok/hello.cmd")).unwrap();
    std::fs::write(work.join("ok/crash.bat"), "@exit /b -1073741819\r\n").unwrap();
    let source = work.join("main.sg");
    std::fs::write(&source, PROGRAM).unwrap();
    let system = std::env::var("SystemRoot").unwrap();
    // `\rooted` is a folder of the drive the program works in: not absolute, not looked in.
    let rooted = work.join("rooted").to_string_lossy()[2..].to_string();
    let path = format!(".;;bin;{rooted};\"{}\";{};{system}\\System32", work.join("with;semicolon").display(), work.join("ok").display());
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_sg")).arg(&source).current_dir(&work).env("PATH", &path).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED, "interpreter: {}", String::from_utf8_lossy(&run.stderr));
    let binary = work.join("main.exe");
    let built = std::process::Command::new(env!("CARGO_BIN_EXE_sg")).arg("build").arg(&source).arg("-o").arg(&binary).output().unwrap();
    assert!(built.status.success(), "sg build: {}", String::from_utf8_lossy(&built.stderr));
    let run = std::process::Command::new(&binary).current_dir(&work).env("PATH", &path).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED, "compiled: {}", String::from_utf8_lossy(&run.stderr));
}

#[cfg(unix)]
fn process_path_lookup_here() {
    use std::os::unix::fs::PermissionsExt;
    const PROGRAM: &str = r#"
void show(read string what, Result<string, ProcessError> done) {
    match done {
        Ok(text) => print($"{what}: {text.trim()}")
        Error(cause) => print($"{what}: {cause}")
    }
}

void main() {
    var list = Command("ls")
    list.args(List<string> { "-d", "/" })
    show("ls", list.output())
    show("here", Command("here").output())
    show("relative", Command("relative").output())
    show("with a slash", Command("./here").output())
}
"#;
    const EXPECTED: &str = "ls: /\nhere: here: not found\nrelative: relative: not found\nwith a slash: here\n";
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("process-path");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(work.join("bin")).unwrap();
    for (path, says) in [("ls", "wrong ls"), ("here", "here"), ("bin/relative", "relative")] {
        let file = work.join(path);
        std::fs::write(&file, format!("#!/bin/sh\necho {says}\n")).unwrap();
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let source = work.join("main.sg");
    std::fs::write(&source, PROGRAM).unwrap();
    let path = ".::bin:/bin:/usr/bin";
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_sg")).arg(&source).current_dir(&work).env("PATH", path).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED, "interpreter: {}", String::from_utf8_lossy(&run.stderr));
    if std::process::Command::new("cc").arg("--version").output().is_err() {
        eprintln!("no C compiler (`cc`) found: the back end is not tested");
        return;
    }
    let (c_file, binary) = (work.join("main.c"), work.join("main"));
    std::fs::write(&c_file, sg::emit_c(PROGRAM, "main.sg", true).unwrap()).unwrap();
    let cc = std::process::Command::new("cc").args(["-std=c11", "-O1"]).args(warnings("")).arg("-o").arg(&binary).args(c_input(&c_file)).arg("-lm").arg("-pthread").output().unwrap();
    assert!(cc.status.success(), "the C compiler rejected it:\n{}", String::from_utf8_lossy(&cc.stderr));
    let run = std::process::Command::new(&binary).current_dir(&work).env("PATH", path).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED, "compiled: {}", String::from_utf8_lossy(&run.stderr));
}

/// The time zone of the system, set by `TZ` to the rules of Central Europe written out (choice
/// 1310), so that no file of the system's zones is needed: an hour ahead of UTC in winter, two in
/// summer, from 02:00 on the last Sunday of March to 03:00 on the last Sunday of October (macOS
/// keeps such rules to the years from 1970 on, glibc does not, so a year before has only winter). The
/// interpreter and compiled code read it with `localtime_r`; Windows does not read `TZ`, so
/// there `ok_time_offset` checks the zone of the machine only against itself.
#[cfg(unix)]
#[test]
fn local_time_zone() {
    const PROGRAM: &str = r#"
void local(int month, int day, int hour, int minute) {
    match DateTimeOffset.local(2026, month, day, hour, minute, 0) {
        Ok(moment) => print($"{month}-{day} {hour}:{minute}: {moment} = {moment.toUtc()}")
        Error(cause) => print($"{month}-{day} {hour}:{minute}: {cause}")
    }
}

void at(read string utc) {
    var moment = DateTime.parse(utc) ?? panic("a moment")
    var seen = moment.toLocal()
    print($"{moment} -> {seen} {seen.offset()} {seen.hour()} {seen.dayOfWeek()}")
}

void atLocal(int year, int month, int day, read string time) {
    var date = Date.of(year, month, day) ?? panic("a day")
    var clock = TimeOfDay.parse(time) ?? panic("a time")
    match date.atLocal(clock) {
        Ok(moment) => print($"{date} {clock}: {moment} = {moment.toUtc()}, {moment.date()} {moment.timeOfDay()}")
        Error(cause) => print($"{date} {clock}: {cause}")
    }
}

void main() {
    at("2026-01-15T12:00:00Z")
    at("2026-07-01T12:00:00Z")
    at("1950-01-15T12:00:00Z")
    at("2026-03-29T00:59:59Z")
    at("2026-03-29T01:00:00Z")
    at("2026-10-25T00:59:59Z")
    at("2026-10-25T01:00:00Z")
    at("2026-12-31T23:30:00Z")
    // The hour skipped in spring, and the hour seen twice in autumn: the earlier of the two.
    local(3, 29, 1, 59)
    local(3, 29, 2, 0)
    local(3, 29, 2, 30)
    local(3, 29, 3, 0)
    local(10, 25, 1, 59)
    local(10, 25, 2, 0)
    local(10, 25, 2, 30)
    local(10, 25, 3, 0)
    // `plus` keeps the offset; through UTC the offset of the new moment.
    var winter = DateTimeOffset.local(2026, 1, 15, 12, 0, 0) ?? panic("a local time")
    var half = Duration.fromSeconds(86400 * 182)
    print(winter.plus(half))
    print(winter.toUtc().plus(half).toLocal())
    // A day and a time of day by the same clocks (choice 3922), the part of a second kept.
    atLocal(2026, 3, 29, "01:59:59.5")
    atLocal(2026, 3, 29, "02:30")
    atLocal(2026, 3, 29, "03:00")
    atLocal(2026, 10, 25, "02:30:00.250")
    atLocal(2026, 10, 25, "03:00")
    atLocal(2026, 12, 31, "23:30")
    atLocal(1, 1, 1, "00:00")
    atLocal(9999, 12, 31, "23:59:59")
}
"#;
    const EXPECTED: &str = "\
2026-01-15T12:00:00Z -> 2026-01-15T13:00:00+01:00 3600s 13 Thursday
2026-07-01T12:00:00Z -> 2026-07-01T14:00:00+02:00 7200s 14 Wednesday
1950-01-15T12:00:00Z -> 1950-01-15T13:00:00+01:00 3600s 13 Sunday
2026-03-29T00:59:59Z -> 2026-03-29T01:59:59+01:00 3600s 1 Sunday
2026-03-29T01:00:00Z -> 2026-03-29T03:00:00+02:00 7200s 3 Sunday
2026-10-25T00:59:59Z -> 2026-10-25T02:59:59+02:00 7200s 2 Sunday
2026-10-25T01:00:00Z -> 2026-10-25T02:00:00+01:00 3600s 2 Sunday
2026-12-31T23:30:00Z -> 2027-01-01T00:30:00+01:00 3600s 0 Friday
3-29 1:59: 2026-03-29T01:59:00+01:00 = 2026-03-29T00:59:00Z
3-29 2:0: SkippedLocalTime
3-29 2:30: SkippedLocalTime
3-29 3:0: 2026-03-29T03:00:00+02:00 = 2026-03-29T01:00:00Z
10-25 1:59: 2026-10-25T01:59:00+02:00 = 2026-10-24T23:59:00Z
10-25 2:0: 2026-10-25T02:00:00+02:00 = 2026-10-25T00:00:00Z
10-25 2:30: 2026-10-25T02:30:00+02:00 = 2026-10-25T00:30:00Z
10-25 3:0: 2026-10-25T03:00:00+01:00 = 2026-10-25T02:00:00Z
2026-07-16T12:00:00+01:00
2026-07-16T13:00:00+02:00
2026-03-29 01:59:59.500: 2026-03-29T01:59:59.500+01:00 = 2026-03-29T00:59:59.500Z, 2026-03-29 01:59:59.500
2026-03-29 02:30:00: SkippedLocalTime
2026-03-29 03:00:00: 2026-03-29T03:00:00+02:00 = 2026-03-29T01:00:00Z, 2026-03-29 03:00:00
2026-10-25 02:30:00.250: 2026-10-25T02:30:00.250+02:00 = 2026-10-25T00:30:00.250Z, 2026-10-25 02:30:00.250
2026-10-25 03:00:00: 2026-10-25T03:00:00+01:00 = 2026-10-25T02:00:00Z, 2026-10-25 03:00:00
2026-12-31 23:30:00: 2026-12-31T23:30:00+01:00 = 2026-12-31T22:30:00Z, 2026-12-31 23:30:00
0001-01-01 00:00:00: OutOfRange
9999-12-31 23:59:59: OutOfRange
";
    const ZONE: &str = "CET-1CEST,M3.5.0,M10.5.0/3";
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("local-time-zone");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let source = work.join("main.sg");
    std::fs::write(&source, PROGRAM).unwrap();
    let run = std::process::Command::new(env!("CARGO_BIN_EXE_sg")).arg(&source).env("TZ", ZONE).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED, "interpreter: {}", String::from_utf8_lossy(&run.stderr));
    if std::process::Command::new("cc").arg("--version").output().is_err() {
        eprintln!("no C compiler (`cc`) found: the back end is not tested");
        return;
    }
    let (c_file, binary) = (work.join("main.c"), work.join("main"));
    std::fs::write(&c_file, sg::emit_c(PROGRAM, "main.sg", true).unwrap()).unwrap();
    let cc = c_command().args(["-std=c11", "-O1"]).args(warnings("")).arg("-o").arg(&binary).args(c_input(&c_file)).arg("-lm").output().unwrap();
    assert!(cc.status.success(), "the C compiler rejected it:\n{}", String::from_utf8_lossy(&cc.stderr));
    let run = std::process::Command::new(&binary).env("TZ", ZONE).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout), EXPECTED, "compiled: {}", String::from_utf8_lossy(&run.stderr));
}

/// The file of a time zone as compiled code reads it once on Linux (`runtime/zone.c`, choice 4371; `-DSG_OWN_ZONE` has it
/// do so on macOS too), held to the C library, which the interpreter asks each time: every change of the clocks from 1700
/// to 2262, to the second. The zones of the system come first, in a program that ends where it would ask the C library,
/// so that none is left to it unseen; then what such a file does not hold, and files spoiled in one place, which are.
#[cfg(unix)]
#[test]
fn time_zones_read_once() {
    const PROGRAM: &str = r#"
int offsetAt(long seconds) {
    return (int)DateTime.fromUnixSeconds(seconds).toLocal().offset().seconds()
}

// Every change of the offset between 1700 and 2262 that a walk by twenty days sees, to the second, and the offsets of
// moments in between.
void main() {
    long at = -8520336000
    int offset = offsetAt(at)
    print($"at first {offset}")
    long sum = 0
    while at < 9214646400 {
        long next = at + 1728000
        int then = offsetAt(next)
        sum = (sum * 31 + then) % 1000000007
        if then != offset {
            long low = at
            long high = next
            while high - low > 1 {
                long middle = low + (high - low) / 2
                if offsetAt(middle) == offset {
                    low = middle
                } else {
                    high = middle
                }
            }
            offset = offsetAt(high)
            print($"{DateTime.fromUnixSeconds(high)} {offset}")
            next = high
        }
        at = next
    }
    print($"sum {sum}")
}
"#;
    const NAMES: &[&str] = &[
        "Europe/Istanbul", "America/New_York", "Australia/Lord_Howe", "Europe/Dublin", "Africa/Casablanca", "America/Nuuk", "Asia/Gaza",
        "Pacific/Apia", "Asia/Kolkata", "Antarctica/Troll", "Etc/GMT-14", "UTC",
    ];
    let database = Path::new("/usr/share/zoneinfo");
    let work = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("time-zones-read-once");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let source = work.join("main.sg");
    std::fs::write(&source, PROGRAM).unwrap();

    // (the zone, whether the C library is not asked)
    let mut zones: Vec<(String, bool)> = Vec::new();
    for name in NAMES {
        // macOS does not take an hour below zero in a rule, as Nuuk's has, and stops changing its clocks after 2037.
        if database.join(name).exists() && !(cfg!(target_os = "macos") && *name == "America/Nuuk") {
            zones.push((name.to_string(), true));
        }
    }
    if zones.is_empty() {
        eprintln!("no time zones in {}: only the rules written out are tested", database.display());
    } else {
        zones.push((":Europe/Istanbul".to_string(), true));
        zones.push((database.join("Asia/Kolkata").display().to_string(), true));
    }
    zones.push((String::new(), true));
    for rule in ["CET-1CEST,M3.5.0,M10.5.0/3", "<+03>-3", "nowhere/at/all", "/", "."] {
        zones.push((rule.to_string(), false));
    }
    if let Ok(file) = std::fs::read(database.join("America/New_York")) {
        // The second block, of moments in 8 bytes, and the rule after it.
        let four = |at: usize| u32::from_be_bytes(file[at..at + 4].try_into().unwrap()) as usize;
        let second = 44 + four(32) * 5 + four(36) * 6 + four(40) + four(28) * 8 + four(24) + four(20);
        let (count, moments) = (four(second + 32), second + 44);
        let rule = file[..file.len() - 1].iter().rposition(|&byte| byte == b'\n').unwrap() + 1;
        let with = |at: usize, bytes: &[u8]| {
            let mut spoiled = file.clone();
            spoiled[at..at + bytes.len()].copy_from_slice(bytes);
            spoiled
        };
        let ruled = |text: &str| [&file[..rule], text.as_bytes(), b"\n"].concat();
        let spoiled = [
            ("empty", Vec::new()),
            ("three-bytes", file[..3].to_vec()),
            ("one-head", file[..44].to_vec()),
            ("one-block", file[..second].to_vec()),
            ("half", file[..moments + count * 4].to_vec()),
            ("no-rule", file[..rule].to_vec()),
            ("no-end", file[..file.len() - 1].to_vec()),
            ("other", with(second, b"TZxx")),
            ("old", with(4, &[0])),
            ("many", with(second + 32, &[0xff; 4])),
            ("no-types", with(second + 36, &[0; 4])),
            ("no-such-type", with(moments + count * 8 + 3, &[200])),
            ("backwards", with(moments + 8, &file[moments + 16..moments + 24])),
            ("days-of-the-year", ruled("EST5EDT,J70,J300")),
            ("no-days", ruled("EST5EDT")),
            ("month-13", ruled("EST5EDT,M13.2.0,M11.1.0")),
            ("more", ruled("EST5EDT,M3.2.0,M11.1.0,M12.1.0")),
        ];
        for (name, bytes) in spoiled {
            let path = work.join(name);
            std::fs::write(&path, bytes).unwrap();
            zones.push((path.display().to_string(), false));
        }
        // Rules a file may hold, which are read: hours past a day and below zero, one offset, minutes and seconds. At
        // the last moment of its list, which says something else, glibc goes by the rule and macOS by the list.
        let rules = [
            ("hours", "<-03>3:30<-02>1:15:30,M2.5.6/26:30:15,M10.1.3/0"),
            ("one-offset", "<+0545>-5:45"),
            ("south", "AEST-10AEDT,M10.1.0,M4.1.0/3"),
            ("below-zero", "<-02>2<-01>,M3.5.0/-1,M10.5.0/0"),
        ];
        for (name, rule) in rules {
            let path = work.join(name);
            std::fs::write(&path, ruled(rule)).unwrap();
            if cfg!(target_os = "linux") {
                zones.push((path.display().to_string(), true));
            }
        }
    }

    let code = sg::emit_c(PROGRAM, "main.sg", true).unwrap();
    let asked = "    time_t at = (time_t)seconds;\n";
    assert_eq!(code.matches(asked).count(), 1, "the call of the C library is written in another way");
    let sanitized = std::env::var_os("SG_NO_SANITIZERS").is_none();
    let programs = in_parallel(&[(true, code.replace(asked, "    abort();\n    time_t at = (time_t)seconds;\n")), (false, code.clone())], |(alone, code)| {
        let stem = if *alone { "alone" } else { "both" };
        let (c_file, binary) = (work.join(format!("{stem}.c")), work.join(stem));
        std::fs::write(&c_file, code).unwrap();
        let mut cc = c_command();
        cc.args(["-std=c11", "-O1", "-DSG_OWN_ZONE"]);
        if sanitized {
            cc.arg(SANITIZED_DEBUG).args(sanitizer_flags(&work));
        } else {
            cc.args(warnings(""));
        }
        let built = cc.arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected it:\n{}", String::from_utf8_lossy(&built.stderr));
        binary
    });
    let failures: Vec<String> = in_parallel(&zones, |(zone, alone)| {
        let said = |command: &mut std::process::Command| {
            let run = command.env("TZ", zone).env("ASAN_OPTIONS", "detect_leaks=0").output().unwrap();
            format!("{}{}{:?}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr), run.status.code())
        };
        let expected = said(std::process::Command::new(env!("CARGO_BIN_EXE_sg")).arg(&source));
        let actual = said(&mut std::process::Command::new(&programs[usize::from(!alone)]));
        let first = expected.lines().zip(actual.lines()).find(|(one, other)| one != other);
        (expected != actual).then(|| format!("TZ={zone}: {first:?}, {} lines and {}", expected.lines().count(), actual.lines().count()))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "the C library first, then the file read once:\n{}", failures.join("\n"));
}

/// `examples/shutdown` sent real signals from outside, as Ctrl-C and `kill` send them, interpreted
/// and compiled (also under the thread sanitizer): with no connection, the first signal ends it;
/// with one open, it stops taking connections and serves that one to its end; a second signal cuts
/// it. Each time it says how many it served and ends with 0. Each signal is sent once the line that
/// shows the last one taken is seen, so none is folded into another.
#[test]
fn shutdown_on_signals() {
    #[cfg(unix)]
    shutdown_on_signals_here();
    #[cfg(windows)]
    shutdown_on_signals_windows();
}

/// `examples/shutdown` on Windows, interpreted and compiled, sent Ctrl-C and Ctrl-Break as a
/// console sends them, and its console closed (choice 1046). A small program of C, `tests/sender.c`,
/// attaches to the server's console and raises the event there, so the tests do not lose their
/// own console; for a closed console it runs the server in a pseudo console of its own and closes
/// that, as Windows Terminal closes a tab. A closed console is `Terminate`.
#[cfg(windows)]
fn shutdown_on_signals_windows() {
    use std::io::{BufRead, Read, Write};
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const CTRL_C: &str = "0";
    const CTRL_BREAK: &str = "1";
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let example = root.join("examples/shutdown");
    let work = root.join("target").join("shutdown");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let sender = program_at(&work, "sender");
    let cc = c_command().arg("-o").arg(&sender).arg(root.join("tests/sender.c")).args(system_libs(&work)).output().unwrap();
    assert!(cc.status.success(), "the C compiler rejected the sender:\n{}", String::from_utf8_lossy(&cc.stderr));
    let binary = program_at(&work, "shutdown");
    let built = std::process::Command::new(env!("CARGO_BIN_EXE_sg")).arg("build").arg(example.join("main.sg")).arg("-o").arg(&binary).output().unwrap();
    assert!(built.status.success(), "sg build: {}", String::from_utf8_lossy(&built.stderr));
    let ways: Vec<(&str, Vec<std::ffi::OsString>)> = vec![("interpreted", vec![env!("CARGO_BIN_EXE_sg").into(), example.join("main.sg").into()]), ("compiled", vec![binary.into()])];
    for (way, command) in &ways {
        for scenario in ["idle", "one open", "cut", "closed"] {
            // A console closed is a pseudo console the sender makes: the server's first line is the
            // sender's, with the server's number.
            let mut server = if scenario == "closed" {
                let mut line = std::ffi::OsString::new();
                for part in command {
                    line.push("\"");
                    line.push(part);
                    line.push("\" ");
                }
                line.push("127.0.0.1:0");
                let mut pty = std::process::Command::new(&sender);
                pty.arg("pty").arg(line).stdin(std::process::Stdio::piped());
                pty
            } else {
                let mut server = std::process::Command::new(&command[0]);
                server.args(&command[1..]).arg("127.0.0.1:0").stdin(std::process::Stdio::null());
                server
            };
            let mut child = server.creation_flags(CREATE_NO_WINDOW).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
            let mut pid = child.id().to_string();
            let (lines, heard) = std::sync::mpsc::channel();
            let stdout = child.stdout.take().unwrap();
            std::thread::spawn(move || {
                for line in std::io::BufReader::new(stdout).lines() {
                    if lines.send(line.unwrap()).is_err() {
                        break;
                    }
                }
            });
            let next = || heard.recv_timeout(std::time::Duration::from_secs(20)).unwrap_or_else(|_| panic!("{way}, {scenario}: the server said nothing more"));
            let mut first = next();
            if scenario == "closed" {
                pid = first.strip_prefix("server ").unwrap_or_else(|| panic!("{way}, {scenario}: {first}")).to_string();
                first = next();
            }
            let port: u16 = first.strip_prefix("listening on port ").and_then(|port| port.parse().ok()).unwrap_or_else(|| panic!("{way}, {scenario}: {first}"));
            let mut said = vec![first];
            let pid = pid;
            let send = |event: &str| {
                let sent = std::process::Command::new(&sender).args([&pid[..], event]).creation_flags(CREATE_NO_WINDOW).status().unwrap();
                assert!(sent.success(), "{way}, {scenario}: the event could not be raised ({sent})");
            };
            let talk = |conn: &mut std::net::TcpStream, text: &str| {
                conn.write_all(text.as_bytes()).unwrap();
                let mut back = vec![0u8; text.len()];
                conn.read_exact(&mut back).unwrap();
                assert_eq!(back, text.as_bytes(), "{way}, {scenario}: the echo");
            };
            match scenario {
                "idle" => send(CTRL_C),
                "closed" => child.stdin.take().unwrap().write_all(b"close\n").unwrap(),
                "one open" => {
                    let mut conn = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
                    talk(&mut conn, "hello");
                    send(CTRL_C);
                    said.push(next());
                    talk(&mut conn, "still served");
                }
                _ => {
                    let mut conn = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
                    talk(&mut conn, "hello");
                    send(CTRL_BREAK);
                    said.push(next());
                    send(CTRL_BREAK);
                    said.push(next());
                    let mut rest = Vec::new();
                    conn.set_read_timeout(Some(std::time::Duration::from_secs(20))).unwrap();
                    assert_eq!(conn.read_to_end(&mut rest).unwrap_or(0), 0, "{way}, {scenario}: the connection was not cut");
                }
            }
            // A server the event did not reach would hold the test: it is stopped after 30 s. What
            // it has loaded is said with it: a console program with `user32` is told of a closed
            // console otherwise than one without.
            let mut waited = 0;
            let status = loop {
                if let Some(status) = child.try_wait().unwrap() {
                    break status;
                }
                if waited == 300 {
                    let loaded = std::process::Command::new("tasklist").args(["/m", "/fi", &format!("PID eq {pid}")]).output().map(|out| String::from_utf8_lossy(&out.stdout).into_owned()).unwrap_or_default();
                    let _ = child.kill();
                    panic!("{way}, {scenario}: the server did not end; it said {said:?}; it had loaded:\n{loaded}");
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
                waited += 1;
            };
            said.extend(heard.iter());
            let mut errors = String::new();
            child.stderr.take().unwrap().read_to_string(&mut errors).unwrap();
            let expected: &[&str] = match scenario {
                "idle" => &["Interrupt: no new connections, waiting for the open ones", "stopped cleanly after 0 connection(s)"],
                "closed" => &["Terminate: no new connections, waiting for the open ones", "stopped cleanly after 0 connection(s)"],
                "one open" => &["Interrupt: no new connections, waiting for the open ones", "stopped cleanly after 1 connection(s)"],
                _ => &[
                    "Interrupt: no new connections, waiting for the open ones",
                    "Interrupt again: cutting the open connections",
                    "a connection was cut",
                    "stopped cleanly after 1 connection(s)",
                ],
            };
            assert_eq!(&said[1..], expected, "{way}, {scenario}; standard error: {errors}");
            assert_eq!(status.code(), Some(0), "{way}, {scenario}: {errors}");
            assert!(errors.is_empty(), "{way}, {scenario}: {errors}");
        }
    }
}

#[cfg(unix)]
fn shutdown_on_signals_here() {
    use std::io::{BufRead, Read, Write};
    extern "C" {
        fn kill(pid: i32, signal: i32) -> i32;
    }
    const INTERRUPT: i32 = 2;
    const TERMINATE: i32 = 15;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let example = root.join("examples/shutdown");
    let work = root.join("target").join("shutdown");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();

    // How the server is started: interpreted, then compiled if there is a C compiler.
    let mut ways: Vec<(String, Vec<std::ffi::OsString>)> = vec![("interpreted".to_string(), vec![env!("CARGO_BIN_EXE_sg").into(), example.join("main.sg").into()])];
    if std::process::Command::new("cc").arg("--version").output().is_ok() {
        let sources = sg::load(&example, false).unwrap();
        let code = sg::emit_c_sources(&sources, true).unwrap();
        let c_file = work.join("shutdown.c");
        std::fs::write(&c_file, &code).unwrap();
        for (name, flags) in [("compiled", &[&["-O1"][..], &BLOCK_SITES_BY_FRAMES].concat()[..]), ("compiled under the thread sanitizer", &["-O1", "-g", "-fsanitize=thread", BLOCK_SITES][..])] {
            let binary = work.join(name.replace(' ', "-"));
            let cc = std::process::Command::new("cc").arg("-std=c11").args(flags).args(warnings("")).arg("-o").arg(&binary).args(c_input(&c_file)).args(sg::emit_c::link_flags(&code)).arg("-lm").arg("-pthread").output().unwrap();
            assert!(cc.status.success(), "the C compiler rejected examples/shutdown ({name}):\n{}", String::from_utf8_lossy(&cc.stderr));
            ways.push((name.to_string(), vec![binary.into()]));
        }
    } else {
        eprintln!("no C compiler (`cc`) found: examples/shutdown is not compiled");
    }

    for (way, command) in &ways {
        for scenario in ["idle", "one open", "cut"] {
            let mut child = std::process::Command::new(&command[0])
                .args(&command[1..])
                .arg("127.0.0.1:0")
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            let pid = child.id() as i32;
            let send = |signal: i32| {
                // SAFETY: the child has not been waited for, so the number is still its own.
                assert_eq!(unsafe { kill(pid, signal) }, 0, "{way}, {scenario}: the signal could not be sent");
            };
            // The lines come through a thread, so a server that says nothing fails the test
            // instead of holding it.
            let (lines, heard) = std::sync::mpsc::channel();
            let stdout = child.stdout.take().unwrap();
            std::thread::spawn(move || {
                for line in std::io::BufReader::new(stdout).lines() {
                    if lines.send(line.unwrap()).is_err() {
                        break;
                    }
                }
            });
            let next = || heard.recv_timeout(std::time::Duration::from_secs(20)).unwrap_or_else(|_| panic!("{way}, {scenario}: the server said nothing more"));
            let first = next();
            let port: u16 = first.strip_prefix("listening on port ").and_then(|port| port.parse().ok()).unwrap_or_else(|| panic!("{way}, {scenario}: {first}"));
            let mut said = vec![first];
            let talk = |conn: &mut std::net::TcpStream, text: &str| {
                conn.write_all(text.as_bytes()).unwrap();
                let mut back = vec![0u8; text.len()];
                conn.read_exact(&mut back).unwrap();
                assert_eq!(back, text.as_bytes(), "{way}, {scenario}: the echo");
            };
            match scenario {
                "idle" => send(INTERRUPT),
                "one open" => {
                    let mut conn = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
                    talk(&mut conn, "hello");
                    send(INTERRUPT);
                    said.push(next());
                    talk(&mut conn, "still served");
                }
                _ => {
                    let mut conn = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
                    talk(&mut conn, "hello");
                    send(TERMINATE);
                    said.push(next());
                    send(TERMINATE);
                    said.push(next());
                    let mut rest = Vec::new();
                    conn.set_read_timeout(Some(std::time::Duration::from_secs(20))).unwrap();
                    assert_eq!(conn.read_to_end(&mut rest).unwrap(), 0, "{way}, {scenario}: the connection was not cut");
                }
            }
            let status = child.wait().unwrap();
            said.extend(heard.iter());
            let mut errors = String::new();
            child.stderr.take().unwrap().read_to_string(&mut errors).unwrap();
            let expected: &[&str] = match scenario {
                "idle" => &["Interrupt: no new connections, waiting for the open ones", "stopped cleanly after 0 connection(s)"],
                "one open" => &["Interrupt: no new connections, waiting for the open ones", "stopped cleanly after 1 connection(s)"],
                _ => &[
                    "Terminate: no new connections, waiting for the open ones",
                    "Terminate again: cutting the open connections",
                    "a connection was cut",
                    "stopped cleanly after 1 connection(s)",
                ],
            };
            assert_eq!(&said[1..], expected, "{way}, {scenario}; standard error: {errors}");
            assert_eq!(status.code(), Some(0), "{way}, {scenario}: {errors}");
            assert!(errors.is_empty(), "{way}, {scenario}: {errors}");
        }
    }
}

/// A library built from SG and called from C (`sg build --library` and `--shared`): the
/// calculator of `examples/calclib`, with its program of C, prints `main.out` as a static
/// library, a shared one and a release build, under the sanitizers too, and leaves nothing
/// behind. Two libraries of SG live in one program, each with its runtime; C calls a library
/// from threads of its own, under the thread sanitizer; plain structs that point at each other
/// are declared in a header C compiles; a panic aborts the program that loaded it; and the
/// checker asks of a library what it gives C.
#[test]
fn libraries() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sg_bin = env!("CARGO_BIN_EXE_sg");
    let work = root.join("target").join("libraries");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let example = root.join("examples/calclib");
    let expected = std::fs::read_to_string(example.join("main.out")).unwrap();
    // A program of C is linked as a program of SG is, with what this system needs after it.
    let system = system_libs(&work);
    let cc = |args: &[&std::ffi::OsStr]| {
        let made = c_command().args(["-std=c11"]).args(args).args(&system).output().unwrap();
        assert!(made.status.success(), "the C compiler rejected {args:?}:\n{}", String::from_utf8_lossy(&made.stderr));
    };
    // What a program that links the static library defines first on Windows (see the header).
    let static_define: &std::ffi::OsStr = if cfg!(windows) { "-DCALCLIB_STATIC".as_ref() } else { "-DCALCLIB_NOTHING".as_ref() };
    let sg = |args: &[&str], dir: &Path| {
        let made = std::process::Command::new(sg_bin).arg("build").args(args).current_dir(dir).output().unwrap();
        assert!(made.status.success(), "sg build {args:?}: {}{}", String::from_utf8_lossy(&made.stdout), String::from_utf8_lossy(&made.stderr));
        String::from_utf8_lossy(&made.stdout).into_owned()
    };
    let main_c = example.join("main.c");
    // What a program of C prints with `printf`: on Windows its standard output is text, and
    // C's library ends each line with `\r\n` there.
    let printed = |out: &[u8]| String::from_utf8_lossy(out).replace("\r\n", "\n");

    // The static library, debug and release, and the shared one.
    for (dir, flag, release) in [("static", "--library", false), ("release", "--library", true), ("shared", "--shared", false)] {
        let out = work.join(dir);
        std::fs::create_dir_all(&out).unwrap();
        let file = match flag {
            "--library" if cfg!(windows) => "calclib.lib".to_string(),
            "--library" => "libcalclib.a".to_string(),
            _ if cfg!(windows) => "calclib.dll".to_string(),
            _ if cfg!(target_os = "macos") => "libcalclib.dylib".to_string(),
            _ => "libcalclib.so".to_string(),
        };
        let mut args = vec![example.to_str().unwrap(), flag, "-o", file.as_str()];
        if release {
            args.push("--release");
        }
        let said = sg(&args, &out);
        assert!(said.starts_with(&format!("built {file}")) && said.contains(" and "), "{said}");
        let header = std::fs::read_to_string(out.join("calclib.h")).unwrap();
        assert!(header.contains("typedef struct Calculator Calculator;") && header.contains("CALCLIB_API int32_t calc_eval(Calculator *calc, const char *text, double *out);"), "{header}");
        let program = program_at(&out, "calc");
        let mut flags: Vec<std::ffi::OsString> = ["-Wall", "-Wextra", "-Werror", "-pedantic", "-o"].iter().map(Into::into).collect();
        flags.push(program.clone().into());
        flags.push("-I".into());
        flags.push(out.clone().into());
        flags.push(main_c.clone().into());
        match flag {
            "--library" => flags.extend([static_define.into(), out.join(&file).into()]),
            // The program lies beside the DLL, where Windows looks for it.
            _ if cfg!(windows) => flags.push(out.join(format!("{file}.lib")).into()),
            _ => flags.extend([format!("-L{}", out.display()).into(), "-lcalclib".into(), format!("-Wl,-rpath,{}", out.display()).into()]),
        }
        cc(&flags.iter().map(|flag| flag.as_os_str()).collect::<Vec<_>>());
        let ran = std::process::Command::new(&program).output().unwrap();
        assert_eq!(printed(&ran.stdout), expected, "{dir}: {}", String::from_utf8_lossy(&ran.stderr));
        assert!(ran.status.success(), "{dir}: {}", String::from_utf8_lossy(&ran.stderr));
        // Only the functions of the header are seen from outside.
        let defined = seen_from_outside(&out.join(&file), flag == "--shared");
        assert!(!defined.is_empty() && defined.iter().all(|name| name.starts_with("calc_")), "{dir} shows more than its functions: {defined:?}");
        if dir == "static" && cfg!(windows) {
            eprintln!("a library built from SG is run under the sanitizers on Linux and macOS, not on Windows");
        }
        if dir == "static" && std::env::var_os("SG_NO_SANITIZERS").is_none() && !cfg!(windows) {
            // The same C under the sanitizers, as one program, and looked at for leaks.
            let code = std::process::Command::new(sg_bin).args(["emit-c", example.to_str().unwrap(), "--library"]).output().unwrap();
            assert!(code.status.success());
            std::fs::write(out.join("calclib.c"), &code.stdout).unwrap();
            let sanitized = out.join("calc-san");
            cc(&["-O1".as_ref(), "-g".as_ref(), "-fsanitize=address,undefined".as_ref(), "-fno-sanitize-recover=all".as_ref(), "-I".as_ref(), out.as_os_str(), "-o".as_ref(), sanitized.as_os_str(), main_c.as_os_str(), out.join("calclib.c").as_os_str()]);
            let ran = std::process::Command::new(&sanitized).output().unwrap();
            assert_eq!(String::from_utf8_lossy(&ran.stdout), expected, "under the sanitizers: {}", String::from_utf8_lossy(&ran.stderr));
            leak_check_sees_a_leak(&work);
            if let Some(report) = left_behind(&program, &sanitized, &[], Path::new("")) {
                panic!("the program of C with the library left memory behind:\n{report}");
            }
        }
    }

    // Two libraries of SG in one program: each has its runtime, and none of its names is seen.
    let other = work.join("other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(
        other.join("words.sg"),
        "// Counts the words of a text with a map and a task, as the calculator uses both.\nint countIn(string text) {\n    var seen = HashSet<string>()\n    for word in text.split(\" \") {\n        if word.length() > 0 {\n            _ = seen.add(word.clone())\n        }\n    }\n    return (int)seen.length()\n}\n\nexport int words_distinct(read CString text) {\n    var copy = string.fromCString(text) ?? \"\"\n    var task = Task.run(countIn, copy)\n    return task.wait()\n}\n\n// C's `long` crosses as it is.\nexport CLong words_next(CLong at) {\n    return (CLong)((long)at + 1)\n}\n\n// An array of arrays as C has it (choice 2396).\npublic struct Grid : ICopyable {\n    int tag\n    int[2][3] cells\n}\n\nexport long words_grid(raw Grid g, raw int[3] rows, nint count) {\n    var grid = unsafe g[0]\n    long sum = grid.tag + grid.cells[1][2]\n    for i in 0..count {\n        var row = unsafe rows[i]\n        sum += row[0] + row[2]\n    }\n    return sum\n}\n",
    )
    .unwrap();
    std::fs::write(
        other.join("both.c"),
        "#include <stdio.h>\n#include \"calclib.h\"\n#include \"words.h\"\nint main(void) {\n    Calculator *calc = calc_new();\n    double value = 0;\n    calc_eval(calc, \"6 * 7\", &value);\n    Grid grid = { 7, { {1, 2, 3}, {4, 5, 6} } };\n    int32_t rows[2][3] = { {10, 0, 20}, {30, 0, 40} };\n    printf(\"%g %d %ld %lld\\n\", value, (int)words_distinct(\"to be or not to be\"), words_next(41L), (long long)words_grid(&grid, rows, 2));\n    calc_free(calc);\n    return 0;\n}\n",
    )
    .unwrap();
    let (calclib, words) = match cfg!(windows) {
        true => ("calclib.lib", "other.lib"),
        false => ("libcalclib.a", "libother.a"),
    };
    sg(&[example.to_str().unwrap(), "--library"], &other);
    sg(&["words.sg", "--library", "-o", words], &other);
    let header = std::fs::read_to_string(other.join("words.h")).unwrap();
    assert!(header.contains("long words_next(long at);"), "{header}");
    assert!(header.contains("int32_t cells[2][3];") && header.contains("int64_t words_grid(Grid *g, int32_t (*rows)[3], int64_t count);"), "{header}");
    let both = program_at(&other, "both");
    cc(&["-Wall".as_ref(), "-Werror".as_ref(), static_define, "-DWORDS_STATIC".as_ref(), "-I".as_ref(), other.as_os_str(), "-o".as_ref(), both.as_os_str(), other.join("both.c").as_os_str(), other.join(calclib).as_os_str(), other.join(words).as_os_str()]);
    let ran = std::process::Command::new(&both).output().unwrap();
    assert_eq!(printed(&ran.stdout), "42 4 42 113\n", "{}", String::from_utf8_lossy(&ran.stderr));

    // C calls the library from threads of its own, each with a calculator, under the thread
    // sanitizer: the runtime starts what it needs on first use, from any thread.
    let threads_c = work.join("threads.c");
    std::fs::write(
        &threads_c,
        "#include <stdio.h>\n#include \"calclib.h\"\nstatic long sum_of(void) {\n    Calculator *calc = calc_new();\n    double sum = 0, value = 0;\n    for (int i = 0; i < 20; i++) {\n        calc_set(calc, \"i\", i);\n        calc_eval(calc, \"x = i * 2\", &value);\n    }\n    calc_sum(calc, \"k + x\", \"k\", 1, 100, &sum);\n    calc_free(calc);\n    return (long)sum;\n}\n#ifdef _WIN32\n#include <windows.h>\nstatic long sums[4];\nstatic DWORD WINAPI work(void *arg) {\n    *(long *)arg = sum_of();\n    return 0;\n}\nint main(void) {\n    HANDLE threads[4];\n    for (int i = 0; i < 4; i++) threads[i] = CreateThread(NULL, 0, work, &sums[i], 0, NULL);\n    WaitForMultipleObjects(4, threads, TRUE, INFINITE);\n    long total = 0;\n    for (int i = 0; i < 4; i++) { CloseHandle(threads[i]); total += sums[i]; }\n    printf(\"%ld\\n\", total);\n    return 0;\n}\n#else\n#include <pthread.h>\nstatic void *work(void *arg) {\n    (void)arg;\n    return (void *)sum_of();\n}\nint main(void) {\n    pthread_t threads[4];\n    for (int i = 0; i < 4; i++) pthread_create(&threads[i], NULL, work, NULL);\n    long total = 0;\n    for (int i = 0; i < 4; i++) { void *got; pthread_join(threads[i], &got); total += (long)got; }\n    printf(\"%ld\\n\", total);\n    return 0;\n}\n#endif\n",
    )
    .unwrap();
    // Windows has no thread sanitizer: there the threads run the static library as it is.
    if cfg!(windows) {
        let threads = program_at(&work, "threads");
        let static_dir = work.join("static");
        cc(&[static_define, "-I".as_ref(), static_dir.as_os_str(), "-o".as_ref(), threads.as_os_str(), threads_c.as_os_str(), static_dir.join("calclib.lib").as_os_str()]);
        let ran = std::process::Command::new(&threads).output().unwrap();
        assert_eq!(printed(&ran.stdout), "35400\n", "{}", String::from_utf8_lossy(&ran.stderr));
        eprintln!("thread sanitizer: not on Windows; the threads of C ran the library without it");
    } else if std::env::var_os("SG_NO_SANITIZERS").is_none() {
        race_check_sees_a_race(&work);
        let racy = work.join("threads-tsan");
        let static_dir = work.join("static");
        cc(&["-O1".as_ref(), "-g".as_ref(), "-fsanitize=thread".as_ref(), "-I".as_ref(), static_dir.as_os_str(), "-o".as_ref(), racy.as_os_str(), threads_c.as_os_str(), static_dir.join("calclib.c").as_os_str()]);
        let ran = std::process::Command::new(&racy).output().unwrap();
        // Each thread: 5050 + 100 * 38.
        assert_eq!(printed(&ran.stdout), "35400\n", "{}", String::from_utf8_lossy(&ran.stderr));
        assert!(ran.status.success() && !String::from_utf8_lossy(&ran.stderr).contains("ThreadSanitizer"), "{}", String::from_utf8_lossy(&ran.stderr));
    }

    // A library that starts no task of its own is called from threads of C just the same: every
    // program with an `export` function is built for several threads (choice 1334), also one
    // whose C calls back from a thread of its own.
    let plain = work.join("plain");
    std::fs::create_dir_all(&plain).unwrap();
    std::fs::write(plain.join("describe.sg"), "// Writes a list into a text and gives its length; no task, no `unsafe`.\nexport long describe(int n) {\n    var items = List<int>()\n    for i in 0..(n % 200) {\n        items.add(i)\n    }\n    var text = $\"the items {items} of {n}\".toString()\n    return text.length()\n}\n").unwrap();
    std::fs::write(plain.join("callback.sg"), "export void tick(int n) {\n    print(n)\n}\n\nvoid main() {\n    tick(1)\n}\n").unwrap();
    for name in ["describe.sg", "callback.sg"] {
        let words: &[&str] = if name == "describe.sg" { &["emit-c", "describe.sg", "--library"] } else { &["emit-c", "callback.sg"] };
        let code = std::process::Command::new(sg_bin).args(words).current_dir(&plain).output().unwrap();
        assert!(code.status.success(), "{}", String::from_utf8_lossy(&code.stderr));
        let code = String::from_utf8_lossy(&code.stdout).into_owned();
        assert!(code.contains("#define SG_THREADS 1\n"), "{name} is not built for several threads");
        if name == "describe.sg" {
            std::fs::write(plain.join("describe.c"), code).unwrap();
        }
    }
    let said = sg(&["describe.sg", "--library", "-o", if cfg!(windows) { "describe.lib" } else { "libdescribe.a" }], &plain);
    assert!(said.starts_with("built "), "{said}");
    let plain_c = plain.join("threads.c");
    std::fs::write(
        &plain_c,
        "#include <stdio.h>\n#include \"describe.h\"\nstatic long sum_of(void) {\n    long total = 0;\n    for (int i = 0; i < 2000; i++) total += (long)describe(i);\n    return total;\n}\n#ifdef _WIN32\n#include <windows.h>\nstatic long sums[4];\nstatic DWORD WINAPI work(void *arg) {\n    *(long *)arg = sum_of();\n    return 0;\n}\nint main(void) {\n    HANDLE threads[4];\n    for (int i = 0; i < 4; i++) threads[i] = CreateThread(NULL, 0, work, &sums[i], 0, NULL);\n    WaitForMultipleObjects(4, threads, TRUE, INFINITE);\n    long total = 0;\n    for (int i = 0; i < 4; i++) { CloseHandle(threads[i]); total += sums[i]; }\n    printf(\"%ld\\n\", total);\n    return 0;\n}\n#else\n#include <pthread.h>\nstatic void *work(void *arg) {\n    (void)arg;\n    return (void *)sum_of();\n}\nint main(void) {\n    pthread_t threads[4];\n    for (int i = 0; i < 4; i++) pthread_create(&threads[i], NULL, work, NULL);\n    long total = 0;\n    for (int i = 0; i < 4; i++) { void *got; pthread_join(threads[i], &got); total += (long)got; }\n    printf(\"%ld\\n\", total);\n    return 0;\n}\n#endif\n",
    )
    .unwrap();
    if cfg!(windows) {
        let threads = program_at(&plain, "threads");
        cc(&["-DDESCRIBE_STATIC".as_ref(), "-I".as_ref(), plain.as_os_str(), "-o".as_ref(), threads.as_os_str(), plain_c.as_os_str(), plain.join("describe.lib").as_os_str()]);
        let ran = std::process::Command::new(&threads).output().unwrap();
        assert!(ran.status.success(), "{}", String::from_utf8_lossy(&ran.stderr));
    } else if std::env::var_os("SG_NO_SANITIZERS").is_none() {
        let racy = plain.join("threads-tsan");
        cc(&["-O1".as_ref(), "-g".as_ref(), "-fsanitize=thread".as_ref(), "-I".as_ref(), plain.as_os_str(), "-o".as_ref(), racy.as_os_str(), plain_c.as_os_str(), plain.join("describe.c").as_os_str()]);
        let ran = std::process::Command::new(&racy).output().unwrap();
        assert!(ran.status.success() && !String::from_utf8_lossy(&ran.stderr).contains("ThreadSanitizer"), "{}", String::from_utf8_lossy(&ran.stderr));
    }

    // Plain structs that point at themselves and at each other, one held by value in the
    // other, and a pointer to a function that names both: the header names first those a
    // struct before them or the function points at, and C compiles it.
    let linked = work.join("linked");
    std::fs::create_dir_all(&linked).unwrap();
    std::fs::write(
        linked.join("nodes.sg"),
        "struct Node {\n    raw Node next\n    raw Owner owner\n    int value\n    CFunc<raw Node, raw Owner, int> visit\n}\n\nstruct Owner {\n    raw Node first\n    Node spare\n}\n\nunion Cell {\n    raw Cell next\n    int value\n}\n\n// Adds up the values of a list.\nexport int nodes_sum(raw Node list, Cell cell) {\n    var sum = 0\n    var at = list\n    while at != null {\n        sum += unsafe at[0].value\n        at = unsafe at[0].next\n    }\n    return sum\n}\n",
    )
    .unwrap();
    std::fs::write(
        linked.join("nodes.c"),
        "#include <stdio.h>\n#include \"nodes.h\"\nint main(void) {\n    Owner owner = {0};\n    Node last = { NULL, &owner, 2, NULL };\n    Node first = { &last, &owner, 40, NULL };\n    Cell cell = { NULL };\n    printf(\"%d\\n\", (int)nodes_sum(&first, cell));\n    return 0;\n}\n",
    )
    .unwrap();
    let nodes_lib = if cfg!(windows) { "nodes.lib" } else { "libnodes.a" };
    sg(&["nodes.sg", "--library", "-o", nodes_lib], &linked);
    let nodes = program_at(&linked, "nodes");
    let nodes_define: &std::ffi::OsStr = if cfg!(windows) { "-DNODES_STATIC".as_ref() } else { "-DNODES_NOTHING".as_ref() };
    cc(&["-Wall".as_ref(), "-Wextra".as_ref(), "-Werror".as_ref(), "-pedantic".as_ref(), nodes_define, "-I".as_ref(), linked.as_os_str(), "-o".as_ref(), nodes.as_os_str(), linked.join("nodes.c").as_os_str(), linked.join(nodes_lib).as_os_str()]);
    let ran = std::process::Command::new(&nodes).output().unwrap();
    assert_eq!(printed(&ran.stdout), "42\n", "{}", String::from_utf8_lossy(&ran.stderr));

    // A panic writes its message and aborts: other threads of the program may be running, so
    // C's `exit` and the program's `atexit` functions do not run.
    let panics_c = work.join("panics.c");
    std::fs::write(&panics_c, "#include <stdio.h>\n#include \"calclib.h\"\nint main(void) {\n    double value = 0;\n    printf(\"before\\n\");\n    fflush(stdout);\n    calc_eval(NULL, \"1\", &value);\n    printf(\"after\\n\");\n    return 0;\n}\n").unwrap();
    let panics = program_at(&work, "panics");
    let static_dir = work.join("static");
    cc(&[static_define, "-I".as_ref(), static_dir.as_os_str(), "-o".as_ref(), panics.as_os_str(), panics_c.as_os_str(), static_dir.join(if cfg!(windows) { "calclib.lib" } else { "libcalclib.a" }).as_os_str()]);
    let ran = std::process::Command::new(&panics).output().unwrap();
    assert_eq!(printed(&ran.stdout), "before\n");
    // The message goes through C's `stderr`, which the program of C keeps as text on Windows.
    let said = printed(&ran.stderr);
    assert!(said.starts_with("panic: C gave `null` to `calc_eval`, which takes a `ref Calculator`\n") && said.contains("api.sg:"), "{said}");
    // `abort`: the signal 6 on Linux and macOS; on Windows C's library ends the process at once
    // (`__fastfail`), with 0xC0000409, as a panic of Rust that aborts does.
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        assert_eq!(ran.status.signal(), Some(6), "a panic in a library aborts: {:?}", ran.status);
    }
    #[cfg(windows)]
    assert_eq!(ran.status.code(), Some(0xC000_0409_u32 as i32), "a panic in a library aborts: {:?}", ran.status);

    // What the checker asks of a library.
    for (name, text, message) in [
        ("main.sg", "export int one() { return 1 }\nvoid main() { }\n", "error: a library has no `main`: C calls its `export` functions"),
        ("none.sg", "int one() { return 1 }\n", "error: a library gives C its `export` functions, and this one has none"),
        ("word.sg", "struct union {\n    List<int> items\n}\nexport union* make() { return new union { items = List<int>() } }\n", "is a word of C"),
        ("dir.sg", "struct DIR {\n    List<int> items\n}\nexport DIR* make() { return new DIR { items = List<int>() } }\n", "`DIR` is declared by a header of C's library or of the system"),
        ("under.sg", "distinct _Id = long\nexport _Id next(_Id id) { return id }\n", "C keeps the names that start with `_` for itself and the system"),
        ("far.sg", "struct Clip {\n    float near\n    float far\n}\nexport Clip clip() { return Clip { near = 1.0, far = 2.0 } }\n", "the field `near` of `Clip`, and `near` is a word of C on Windows"),
        ("delete.sg", "export int delete(int x) { return x }\n", "`delete` is a word of C++, which may include the header of a library too"),
        ("nullptr.sg", "export int nullptr(int x) { return x }\n", "`nullptr` is a word of C\n"),
        ("friend.sg", "struct Point {\n    int template\n    int friend\n}\nexport int first(Point p) { return p.template }\n", "the field `template` of `Point`, and `template` is a word of C++"),
        ("bool.sg", "struct Kind {\n    int bool\n}\nexport int first(Kind k) { return k.bool }\n", "the field `bool` of `Kind`, and `bool` is a word of C\n"),
        ("typename.sg", "distinct typename = long\nexport typename next(typename id) { return id }\n", "the header of the library names `typename`, and `typename` is a word of C++"),
        ("plain.sg", "struct Point {\n    int x\n}\nexport Point* make() { return new Point { x = 1 } }\n", "error: C calls `make`, and cannot take a `Point*` from it"),
        ("borrow.sg", "struct Box {\n    List<int> items\n}\nexport read Box give(read Box b) from b { return b }\n", "give C the value itself: `Box*`"),
    ] {
        let file = work.join(name);
        std::fs::write(&file, text).unwrap();
        let made = std::process::Command::new(sg_bin).args(["build", name, "--library"]).current_dir(&work).output().unwrap();
        let said = String::from_utf8_lossy(&made.stderr);
        assert!(!made.status.success() && said.contains(message), "{name}: {said}");
    }
    let clash = work.join("clash");
    std::fs::create_dir_all(clash.join("a")).unwrap();
    std::fs::create_dir_all(clash.join("b")).unwrap();
    std::fs::write(clash.join("a/a.sg"), "public struct Item {\n    public List<int> items\n}\n").unwrap();
    std::fs::write(clash.join("b/b.sg"), "public enum Item {\n    One\n}\n").unwrap();
    std::fs::write(clash.join("lib.sg"), "use a\nuse b\nexport a.Item* first() { return new a.Item { items = List<int>() } }\nexport b.Item* second() { return new b.Item.One }\n").unwrap();
    let made = std::process::Command::new(sg_bin).args(["build", ".", "--library"]).current_dir(&clash).output().unwrap();
    let said = String::from_utf8_lossy(&made.stderr);
    assert!(!made.status.success() && said.contains("the header of the library would name two types `Item`"), "{said}");
}

/// The names a library built from SG lets others see: the functions it defines, by `nm`, or on
/// Windows by LLVM's `llvm-nm` for a static library (without what Microsoft's headers define
/// inline) and `llvm-readobj` for what a DLL exports.
fn seen_from_outside(file: &Path, shared: bool) -> Vec<String> {
    let tool = |name: &str| -> std::ffi::OsString {
        if !cfg!(windows) {
            return name.into();
        }
        let beside = sg::cc::compiler().ok().and_then(|cc| Path::new(&cc).parent().map(|dir| dir.join(format!("{name}.exe")))).filter(|path| path.exists());
        beside.map_or_else(|| name.into(), PathBuf::into_os_string)
    };
    if cfg!(windows) && shared {
        let read = std::process::Command::new(tool("llvm-readobj")).arg("--coff-exports").arg(file).output().unwrap();
        assert!(read.status.success(), "llvm-readobj: {}", String::from_utf8_lossy(&read.stderr));
        return String::from_utf8_lossy(&read.stdout).lines().filter_map(|line| line.trim().strip_prefix("Name: ")).map(str::to_string).collect();
    }
    let names = std::process::Command::new(tool(if cfg!(windows) { "llvm-nm" } else { "nm" })).arg("-g").arg(file).output().unwrap();
    assert!(names.status.success(), "nm: {}", String::from_utf8_lossy(&names.stderr));
    let listed = String::from_utf8_lossy(&names.stdout).into_owned();
    let defined = listed.lines().filter(|line| line.contains(" T ")).map(|line| line.rsplit(' ').next().unwrap().trim_start_matches('_').to_string());
    // Microsoft's headers of C define `printf` and its kin inline, and every object that calls
    // one carries them, each once in the program however many objects do: not names of SG.
    let microsofts = |name: &String| cfg!(windows) && (name.contains("printf") || name.contains("scanf") || name.starts_with("local_stdio"));
    defined.filter(|name| !microsofts(name)).collect()
}

/// The interpreter keeps the values it gave C by their address, and checks what C gives back:
/// an address it did not give, one of another type, one given back already, one lent in a way
/// the rules of borrowing forbid, and `null` where none is taken are panics. Compiled code
/// checks `null` only.
#[test]
fn handles_misused() {
    const PROGRAM: &str = r#"
extern "./native.c" {
    void misuse(int how)
}

struct Tally {
    List<int> seen
}

struct Other {
    List<int> seen
}

export Tally* tally_new() {
    return new Tally { seen = List<int>() }
}

export Other* other_new() {
    return new Other { seen = List<int>() }
}

export void tally_add(ref Tally tally, int n) {
    tally.seen.add(n)
}

export nint tally_count(read Tally tally) {
    return tally.seen.length()
}

// Calls C back while it changes the tally.
export void tally_each(ref Tally tally, CFunc<raw void, void> visit, raw void data) {
    tally.seen.add(0)
    unsafe visit(data)
}

export void tally_free(Tally* tally) {
    _ = tally
}

export nint text_length(read CString text) {
    var made = string.fromCString(text) ?? ""
    return made.length()
}

void main(List<string> args) {
    unsafe misuse(int.parse(args[0]) ?? 0)
    print("no panic")
}
"#;
    const NATIVE: &str = r#"
#include <stddef.h>
static void *kept = NULL;
static void reads(void *tally) { (void)tally_count(tally); }
static void frees(void *tally) { tally_free(tally); }
static void misuse(int32_t how) {
    void *tally = tally_new();
    int local = 0;
    switch (how) {
    case 0: tally_add(tally, 1); tally_free(tally); break;
    case 1: tally_free(tally); tally_add(tally, 1); break;
    case 2: tally_add(&local, 1); break;
    case 3: tally_add(other_new(), 1); break;
    case 4: tally_each(tally, reads, tally); break;
    case 5: kept = tally; tally_each(tally, frees, tally); break;
    case 6: tally_free(NULL); break;
    case 7: (void)text_length(NULL); break;
    }
}
"#;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("handles-misused");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    std::fs::write(work.join("main.sg"), PROGRAM).unwrap();
    std::fs::write(work.join("native.c"), NATIVE).unwrap();
    let cases: [(&str, &str); 8] = [
        ("0", "no panic\n"),
        ("1", "panic: C gave `tally_add` an address that holds no `Tally`\n"),
        ("2", "panic: C gave `tally_add` an address that holds no `Tally`\n"),
        ("3", "panic: C gave `tally_add` an `Other` where it takes a `Tally`\n"),
        ("4", "panic: C gave `tally_count` a `Tally` that a call of `tally_each` in progress changes\n"),
        ("5", "panic: C gave `tally_free` a `Tally` that a call of `tally_each` in progress changes\n"),
        ("6", "panic: C gave `null` to `tally_free`, which takes a `Tally*`\n"),
        ("7", "panic: C gave `null` to `text_length`, which takes a `read CString`\n"),
    ];
    for (how, said) in cases {
        let ran = std::process::Command::new(env!("CARGO_BIN_EXE_sg")).args(["main.sg", how]).current_dir(&work).output().unwrap();
        let all = format!("{}{}", String::from_utf8_lossy(&ran.stdout), String::from_utf8_lossy(&ran.stderr));
        assert!(all.starts_with(said), "case {how}: {all}");
        assert_eq!(ran.status.code(), Some(if how == "0" { 0 } else { 1 }), "case {how}: {all}");
    }
    // Compiled, the program checks `null` alone, with the same message and its hint.
    let sources = sg::load(&work.join("main.sg"), false).unwrap();
    let (c_file, binary) = (work.join("out.c"), program_at(&work, "out"));
    std::fs::write(&c_file, sg::emit_c_sources(&sources, true).unwrap()).unwrap();
    let cc = c_command().args(["-std=c11", "-O1"]).args(warnings("")).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
    assert!(cc.status.success(), "{}", String::from_utf8_lossy(&cc.stderr));
    for (how, said) in [cases[0], cases[6], cases[7]] {
        let ran = std::process::Command::new(&binary).arg(how).output().unwrap();
        let all = format!("{}{}", String::from_utf8_lossy(&ran.stdout), String::from_utf8_lossy(&ran.stderr));
        assert!(all.starts_with(said), "compiled case {how}: {all}");
        if how == "6" {
            assert!(all.contains("hint: a parameter C may give `null` is written `Tally*?`"), "{all}");
        }
    }
}

/// `-L folder`: the libraries of the `extern` blocks are looked for there when a program is
/// linked and when it starts, by the interpreter, a built program and the program of tests; of
/// the names a block gives, the first found is linked. A folder that is not there, or that
/// others may write into, is an error. The program of tests starts itself again for each test
/// from the path the system gives, also when it was started by a name found on `PATH`.
#[test]
fn library_folders() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let sg_bin = env!("CARGO_BIN_EXE_sg");
    let work = root.join("target").join("library-folders");
    let _ = std::fs::remove_dir_all(&work);
    let lib = work.join("lib");
    let bin = work.join("bin");
    let elsewhere = work.join("elsewhere");
    for dir in [&lib, &bin, &elsewhere] {
        std::fs::create_dir_all(dir).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    std::fs::write(lib.join("folder.c"), "#ifdef _WIN32\n__declspec(dllexport)\n#endif\nint sgfolder_twice(int n) { return n * 2; }\n").unwrap();
    // On Windows a DLL, `sgfolder.dll`, and the import library a program links, `sgfolder.lib`.
    let file = if cfg!(windows) {
        "sgfolder.dll"
    } else if cfg!(target_os = "macos") {
        "libsgfolder.dylib"
    } else {
        "libsgfolder.so"
    };
    let mut cc = c_command();
    cc.arg("-shared");
    if !cfg!(windows) {
        cc.arg("-fPIC");
    }
    cc.arg("-o").arg(lib.join(file)).arg(lib.join("folder.c"));
    if cfg!(target_os = "macos") {
        cc.arg("-Wl,-install_name,@rpath/libsgfolder.dylib");
    }
    let made = cc.output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let block = "extern \"sgfolder_none\", \"sgfolder\" {\n    int sgfolder_twice(int n)\n}\n";
    std::fs::write(work.join("p.sg"), format!("{block}\nvoid main() {{\n    print(unsafe sgfolder_twice(21))\n}}\n")).unwrap();
    std::fs::write(work.join("t.sg"), format!("{block}\ntest \"twice\" {{\n    assert(unsafe sgfolder_twice(21) == 42)\n}}\n")).unwrap();
    let sg = |args: &[&str]| std::process::Command::new(sg_bin).args(args).current_dir(&work).env_remove("LD_LIBRARY_PATH").env_remove("DYLD_LIBRARY_PATH").output().unwrap();
    let said = |run: &std::process::Output| format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));

    // The interpreter, both ways of writing it.
    for args in [&["-L", "lib", "p.sg"][..], &["-Llib", "p.sg"][..]] {
        let run = sg(args);
        assert_eq!(said(&run), "42\n", "sg {args:?}");
    }
    // A built program finds the library where it starts, without `LD_LIBRARY_PATH`; on Windows,
    // which has no `rpath`, the DLL is copied beside it.
    let run = sg(&["build", "p.sg", "-L", "lib", "-o", "bin/p"]);
    assert!(run.status.success(), "{}", said(&run));
    if cfg!(windows) {
        assert!(said(&run).contains("sgfolder.dll beside the program") && bin.join("sgfolder.dll").exists(), "{}", said(&run));
        let again = sg(&["build", "p.sg", "-L", "lib", "-o", "bin/p"]);
        assert!(again.status.success() && !said(&again).contains("copied"), "the same DLL is not copied twice: {}", said(&again));
    }
    let run = std::process::Command::new(program_at(&bin, "p")).current_dir(&elsewhere).env_remove("LD_LIBRARY_PATH").env_remove("DYLD_LIBRARY_PATH").output().unwrap();
    assert_eq!(said(&run), "42\n");
    // The tests, interpreted and compiled.
    for args in [&["test", "-L", "lib", "t.sg"][..], &["test", "t.sg", "--compiled", "-L", "lib"][..]] {
        let run = sg(args);
        assert!(run.status.success() && said(&run).contains("ok    twice"), "sg {args:?}: {}", said(&run));
    }
    // The program of tests started by a name found on `PATH`, from another folder.
    let run = sg(&["build", "t.sg", "--test", "-L", "lib", "-o", "bin/tests-of-folders"]);
    assert!(run.status.success(), "{}", said(&run));
    let run = std::process::Command::new("tests-of-folders").current_dir(&elsewhere).env("PATH", &bin).output().unwrap();
    // How it ended is told too: once, on a loaded macOS, it failed and had said nothing.
    assert!(run.status.success() && said(&run).contains("ok    twice"), "{:?}: {}", run.status, said(&run));

    // Without the folder neither name is found, and the error says so at the block.
    let run = sg(&["p.sg"]);
    assert!(said(&run).contains("none of the libraries this `extern` block names was found: `sgfolder_none`, `sgfolder`"), "{}", said(&run));
    let run = sg(&["build", "p.sg", "-o", "bin/q"]);
    assert!(!run.status.success() && said(&run).contains("none of the libraries"), "{}", said(&run));
    // A folder that is not there, and on Linux and macOS one others may write into.
    let run = sg(&["-L", "nowhere", "p.sg"]);
    assert_eq!((run.status.code(), said(&run)), (Some(2), "error: -L nowhere: no such folder\n".to_string()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let open = work.join("open");
        std::fs::create_dir_all(&open).unwrap();
        std::fs::set_permissions(&open, std::fs::Permissions::from_mode(0o777)).unwrap();
        let run = sg(&["build", "p.sg", "-L", "open", "-o", "bin/q"]);
        assert!(run.status.code() == Some(2) && said(&run).contains("-L open: others may write into this folder"), "{}", said(&run));
    }
    // `emit-c` links nothing, but says on its first line which of the names it found there.
    let run = sg(&["emit-c", "p.sg", "-L", "lib"]);
    let first = String::from_utf8_lossy(&run.stdout).lines().next().unwrap_or_default().to_string();
    assert!(run.status.success() && first.contains("-lsgfolder") && !first.contains("sgfolder_none"), "{first}{}", said(&run));
    let run = sg(&["emit-c", "p.sg"]);
    assert!(!run.status.success() && said(&run).contains("none of the libraries"), "{}", said(&run));
}

/// The count of blocks a debug build keeps, tried on programs made to leak: a block taken and
/// never given back, one given back that was not taken, and a block a test leaves. A count that
/// does not see them must not let the programs pass. A release build has no count.
#[test]
fn block_count_sees_a_leak() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("block-count");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let program = "void main() {\n    var words = List<string>()\n    words.add(\"one\".repeat(3))\n    print(words.length())\n}\n";
    let tests = "test \"a test\" {\n    var words = List<string>()\n    words.add(\"one\".repeat(3))\n    assert(words.length() == 1)\n}\n";
    let check = "#if SG_COUNT\n        if (SG_BLOCKS_LEFT(\"the program\", 0)) return 1;";
    let cases = [
        ("taken", program, false, check, format!("    (void)malloc(24);\n{check}"), "leak: the program ended with 1 block of memory never given back"),
        ("given", program, false, check, format!("    free((malloc)(24));\n{check}"), "leak: the program gave back 1 block of memory more than it took"),
        ("test", tests, true, "    test->run();\n", "    test->run();\n    (void)malloc(24);\n".to_string(), "leak: the test ended with 1 block of memory never given back"),
    ];
    for (name, source, tests, find, put, report) in cases {
        let sources = sg::Sources::single(source, &format!("{name}.sg"));
        let code = match tests {
            true => sg::emit_c_tests(&sources, true),
            false => sg::emit_c_sources(&sources, true),
        }
        .unwrap();
        assert!(code.contains(find), "{name}: the place to leak at is not in the C");
        let c_file = work.join(format!("{name}.c"));
        std::fs::write(&c_file, code.replacen(find, &put, 1)).unwrap();
        let binary = program_at(&work, name);
        let cc = c_command().args(["-std=c11", "-o"]).arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(cc.status.success(), "{name}: {}", String::from_utf8_lossy(&cc.stderr));
        let run = std::process::Command::new(&binary).output().unwrap();
        let said = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
        assert!(!run.status.success() && said.contains(report) && said.contains("note: safe SG gives back every block it takes, so this is a mistake in sg"), "{name}: the count of blocks does not see a leak that is there, so it cannot be trusted:\n{said}");
    }
    let release = sg::emit_c_sources(&sg::Sources::single(program, "release.sg"), false).unwrap();
    assert!(release.contains("#define SG_COUNT 0\n"));
}

/// Where the blocks left at the end were taken, as `BLOCK_SITES` has it told, tried on a program made
/// to leave two: one never given back, and one a thread gives back a moment after the end, which is
/// no leak and is told apart. That thread waits until the list of the blocks has been read, not for a
/// time: on a busy machine the reading took longer than the 0.1 s it once slept. Windows has no calls
/// to ask the sanitizers for. The stack is guarded, as GCC does by itself on Ubuntu alone: a call
/// declared with a number of four bytes that writes eight was seen only there.
#[test]
#[cfg(not(windows))]
fn block_sites_tell_where() {
    if std::env::var_os("SG_NO_SANITIZERS").is_some() {
        return;
    }
    let work = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("block-sites");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let code = sg::emit_c("void main() {\n    print(\"one\")\n}\n", "left.sg", true).unwrap();
    let (check, main) = ("#if SG_COUNT\n        if (SG_BLOCKS_LEFT(\"the program\", 0)) return 1;", "\nstatic int sg_main(");
    let (tell, read) = ("static void sg_left_tell(void) {", "    nanosleep(&(struct timespec){ 0, 300000000 }, NULL);\n");
    assert!([check, main, tell, read].iter().all(|place| code.matches(place).count() == 1), "the places to leak at and to wait at are not in the C");
    let later = "\n#include <pthread.h>\n#include <time.h>\nstatic int was_read, was_given;\nstatic void wait_for(int* door) { while (!__atomic_load_n(door, __ATOMIC_ACQUIRE)) nanosleep(&(struct timespec){ 0, 1000000 }, NULL); }\n\
                 static void* gives_back_later(void* p) { wait_for(&was_read); free(p); __atomic_store_n(&was_given, 1, __ATOMIC_RELEASE); return NULL; }\n\
                 void the_list_was_read(void) { __atomic_store_n(&was_read, 1, __ATOMIC_RELEASE); wait_for(&was_given); }\n\
                 __attribute__((noinline)) static void* taken_for_good(void) { return malloc(24); }\n__attribute__((noinline)) static void* taken_for_a_moment(void) { return malloc(24); }\n\
                 static void leaves_two(void) { pthread_t thread; (void)taken_for_good(); pthread_create(&thread, NULL, gives_back_later, taken_for_a_moment()); pthread_detach(thread); }\nstatic int sg_main(";
    let c_file = work.join("left.c");
    let code = code.replacen(tell, &format!("void the_list_was_read(void);\n{tell}"), 1).replacen(read, "    the_list_was_read();\n", 1);
    std::fs::write(&c_file, code.replacen(main, later, 1).replacen(check, &format!("    leaves_two();\n{check}"), 1)).unwrap();
    for flags in [&["-fsanitize=address", BLOCK_SITES][..], &["-fsanitize=thread", BLOCK_SITES][..], &BLOCK_SITES_BY_FRAMES[..], &[&["-O1", "-g0"][..], &BLOCK_SITES_BY_FRAMES].concat(), &["-fsanitize=thread"][..]] {
        let binary = program_at(&work, &flags.concat().replace(['-', '='], ""));
        let cc = c_command().args(["-std=c11", "-O0", "-g", "-pthread", "-fstack-protector-strong"]).args(flags).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(cc.status.success(), "{flags:?}: {}", String::from_utf8_lossy(&cc.stderr));
        // LeakSanitizer would tell of the first block too, in words of its own.
        let run = std::process::Command::new(&binary).env("ASAN_OPTIONS", "detect_leaks=0").output().unwrap();
        let said = String::from_utf8_lossy(&run.stderr);
        assert!(!run.status.success() && said.contains("leak: the program ended with 2 blocks of memory never given back"), "{flags:?}: {said}");
        // The calls of a block follow the line that says how many were taken there.
        let before = |function: &str| {
            let at = said.find(function)?;
            said[..at].lines().rfind(|line| line.contains(" taken here, ")).map(str::trim)
        };
        if flags.contains(&BLOCK_SITES) {
            assert_eq!(before("taken_for_good"), Some("1 taken here, 0 of them given back within 0.3 s of the end:"), "{flags:?}: {said}");
            assert_eq!(before("taken_for_a_moment"), Some("1 taken here, 1 of them given back within 0.3 s of the end:"), "{flags:?}: {said}");
            // Both blocks were taken from calls of `leaves_two`, and each is told with its line;
            // the plain builds of the tests carry no lines, and there it is part of another function.
            let calls: Vec<&str> = said.lines().filter(|line| line.contains(" leaves_two ")).collect();
            assert!(flags.contains(&"-g0") || calls.len() == 2 && calls.iter().all(|line| line.contains("left.c:")), "{flags:?}: {said}");
        } else {
            assert!(!said.contains("taken here"), "{flags:?}: {said}");
        }
    }
    // The list does not hide a block from what looks for leaks, which takes one whose address
    // stands somewhere for one in use (choice 4392).
    let named = |flags: &[&str]| program_at(&work, &flags.concat().replace(['-', '='], ""));
    let seen = left_behind(&named(&BLOCK_SITES_BY_FRAMES), &named(&["-fsanitize=address", BLOCK_SITES]), &[], Path::new(""));
    assert!(seen.as_deref().is_some_and(|told| told.contains("1 leak for ") || told.contains("LeakSanitizer: detected")), "{seen:?}");
}

/// The count of blocks at the end of a program on its own (`tests/runtime/count.c`, choice 4524), after the C of a small
/// program with tasks. A block that a thread gives back a moment after the count began, and one that the runtime says a
/// moment later it keeps no more, are no leak: the count looks again and finds none. A block nobody gives back is told as
/// before. Built to look once (`-DSG_COUNT_AGAIN_NS=0`), as the count did, it has to tell of all three: a count that did not
/// see the first two would prove nothing of the looks that follow.
#[test]
fn compiled_count_looks_again() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-count");
    std::fs::create_dir_all(&work).unwrap();
    let program = "int one() {\n    return 1\n}\n\nvoid main() {\n    print(Task.run(one).wait())\n}\n";
    let runtime = sg::emit_c(program, "count.sg", true).unwrap();
    let own = std::fs::read_to_string(root.join("tests/runtime/count.c")).unwrap();
    let c_file = work.join("count.c");
    std::fs::write(&c_file, format!("#define main sg_program_main\n{runtime}\n{own}")).unwrap();
    let (taken, given) = ("leak: the program ended with 1 block of memory never given back", "leak: the program gave back 1 block of memory more than it took");
    // (the label, the flag, the leaks it tells of)
    let builds = [("again", None, vec![taken]), ("once", Some("-DSG_COUNT_AGAIN_NS=0"), vec![taken, given, taken])];
    let failures: Vec<String> = in_parallel(&builds, |(label, flag, leaks)| {
        let binary = program_at(&work, &format!("count-{label}"));
        let mut cc = c_command();
        let built = cc.args(["-std=c11", "-O1", "-g"]).args(warnings("count")).args(flag).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(built.status.success(), "the C compiler rejected count.c ({label}):\n{}", String::from_utf8_lossy(&built.stderr));
        let run = output_within(&mut std::process::Command::new(&binary), &format!("count-{label}"));
        let (out, said) = (String::from_utf8_lossy(&run.stdout).replace('\r', ""), String::from_utf8_lossy(&run.stderr).replace('\r', ""));
        let told: Vec<&str> = said.lines().filter(|line| line.starts_with("leak: ")).collect();
        (out != "ok\n" || told != *leaks || !run.status.success()).then(|| format!("--- the count of blocks ({label}), {}\n{out}{said}", exit_line(run.status.code())))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A connection that hangs up, and a program that ends because it did (`tests/runtime/hangs_up.sg`, choice 4524). The
/// thread of the loop of the network that sees the close cancels the source the server gave it for that, which wakes the
/// page, and lets the source go after the cancel. The C is made to wait 50 ms between the two, as a thread taken off its
/// core there does and longer than the 20 ms a server takes to stop, so the program ends while that thread still holds
/// the source: one block more than the runtime keeps. The count at the end finds it, looks again and finds none, in each
/// of five runs. Built to look once (`-DSG_COUNT_AGAIN_NS=0`), as the count did, the same program is told to have left a
/// block in at least one run of five: so programs of HTTP ended five times, four of them on CI, and never when they were
/// run again.
#[test]
fn compiled_hang_up_as_the_program_ends() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("compiled-hang-up");
    std::fs::create_dir_all(&work).unwrap();
    let source = std::fs::read_to_string(root.join("tests/runtime/hangs_up.sg")).unwrap();
    let code = sg::emit_c(&source, "hangs_up.sg", true).unwrap();
    let (lets_go, waits) = ("    sg_cancel_now(hang);\n    sg_cancel_less(hang);\n", "    sg_cancel_now(hang);\n    sg_count_pause(50000000);\n    sg_cancel_less(hang);\n");
    assert_eq!(code.matches(lets_go).count(), 1, "the place where the thread of the loop lets go of the source it cancelled is not in the C");
    let code = code.replacen(lets_go, waits, 1);
    let c_file = work.join("hangs_up.c");
    std::fs::write(&c_file, &code).unwrap();
    let leak = "leak: the program ended with 1 block of memory never given back";
    // (the label, the flag)
    let builds = [("again", None), ("once", Some("-DSG_COUNT_AGAIN_NS=0"))];
    let failures: Vec<String> = in_parallel(&builds, |&(label, flag)| {
        let binary = program_at(&work, &format!("hangs_up-{label}"));
        // Not optimized: the C of a program of HTTP is large (see `address_level`).
        let mut cc = c_command();
        cc.args(["-std=c11", "-O0"]).args(flag).arg("-o").arg(&binary).args(c_input(&c_file)).args(libraries_of(&code, &binary)).args(system_libs(&work));
        let built = built(cc, &code);
        assert!(built.status.success(), "the C compiler rejected hangs_up.sg ({label}):\n{}", String::from_utf8_lossy(&built.stderr));
        let mut told = 0;
        for round in 1..=5 {
            let run = output_within(std::process::Command::new(&binary).current_dir(&work).env("PATH", tool_path()), &format!("hangs_up-{label}"));
            let (out, said) = (String::from_utf8_lossy(&run.stdout).replace('\r', ""), String::from_utf8_lossy(&run.stderr).replace('\r', ""));
            if flag.is_some() {
                told += usize::from(said.contains(leak) && !run.status.success());
            } else if out != "the client went: true\nstopped\n" || !said.is_empty() || !run.status.success() {
                return Some(format!("--- hangs_up ({label}), run {round}, {}\n{out}{said}", exit_line(run.status.code())));
            }
        }
        (flag.is_some() && told == 0).then(|| format!("--- hangs_up ({label}): the thread of the loop held the source for 50 ms after the program went on, and one look never found it in five runs: this test would not see the count stop looking again"))
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A `CancellationSource` set to cancel itself later and then let go is seen by nobody, so the
/// clock does not keep it until its time: a server that sets one for each connection to a minute
/// would otherwise hold every connection's source, and its place on the clock, for that minute
/// (a million of them took 470 MB). The C of the program is made to fail when the clock still
/// holds more than the one source the program keeps. A source that only the one linked to it still
/// holds goes with that one.
#[test]
fn a_source_let_go_leaves_the_clock() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("source-let-go");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let source = "async Result<void, IoError> main() {\n    var outer = CancellationSource()\n    var kept = CancellationSource()\n    kept.cancelAfter(60000)\n    for _ in 0..1000 {\n        var s = CancellationSource()\n        s.cancelAfter(60000)\n        var l = CancellationSource.linked(outer.token())\n        l.cancelAfter(60000)\n        var last = CancellationSource.linked(l.token())\n        l = CancellationSource()\n        _ = last.isCancelled()\n    }\n    var short = CancellationSource()\n    short.cancelAfter(5)\n    _ = await Task.delay(1000, short.token())\n    print(\"done\")\n    print(kept.isCancelled())\n    return Ok()\n}\n";
    let code = sg::emit_c_sources(&sg::Sources::single(source, "let_go.sg"), false).unwrap();
    let find = "sg_out_put(\"done\\n\", 5);";
    assert!(code.contains(find), "the place to look at the clock is not in the C");
    // Every thread keeps the limits it set, and what else waits for the clock is in one place (choice 4136).
    let held = "int64_t held_ = sg_delays.len; for (int i = 0; i < SG_LIMITS; i++) held_ += sg_limits_all[i].heap.len;";
    let put = format!("{held} if (held_ != 1) {{ fprintf(stderr, \"the clock holds %d\\n\", (int)held_); exit(3); }} {find}");
    let c_file = work.join("let_go.c");
    std::fs::write(&c_file, code.replacen(find, &put, 1)).unwrap();
    let binary = program_at(&work, "let_go");
    let cc = c_command().args(["-std=c11", "-o"]).arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
    assert!(cc.status.success(), "{}", String::from_utf8_lossy(&cc.stderr));
    let run = std::process::Command::new(&binary).output().unwrap();
    let said = format!("{}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
    assert!(run.status.success() && said == "done\nfalse\n", "{said}");
}

/// A const calls no function (choice 1606), so one that would never end is refused at once,
/// at its call, before anything runs: it once ran until a budget of steps was spent.
#[test]
fn const_that_would_spin_is_refused() {
    let source = "int spin() {\n    var n = 0\n    while n >= 0 {\n        n = n + 1 - 1\n    }\n    return n\n}\n\nconst int Spun = spin()\n\nvoid main() {\n    print(Spun)\n}\n";
    let started = std::time::Instant::now();
    let error = sg::emit_c(source, "spin.sg", true).expect_err("a const that calls is refused");
    let error = error.first();
    assert_eq!(error.msg, "a const calls no function");
    assert_eq!(&source[error.span.start..error.span.end], "spin");
    assert!(started.elapsed() < std::time::Duration::from_secs(2), "refusing it took {:?}", started.elapsed());
}

/// A program nests at most 1000 deep (choice 1342), and one nested far deeper is that error,
/// found quickly and in little memory: without the bound the parser, the checker or the reading
/// of the module names (`a.b.b...`) overflowed the stack, took minutes or gigabytes.
#[test]
fn deep_sources_are_errors() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("deep-sources");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let n = 100_000;
    let sources = [
        ("parens", format!("void main() {{\n    var x = {}1{}\n    print(x)\n}}\n", "(".repeat(n), ")".repeat(n))),
        ("unary", format!("void main() {{\n    var x = {}1\n    print(x)\n}}\n", "-".repeat(n))),
        ("blocks", format!("void main() {{\n{}{}}}\n", "if true {\n".repeat(n), "}\n".repeat(n))),
        ("chain", format!("void main() {{\n    var x = 1{}\n    print(x)\n}}\n", " + 1".repeat(n))),
        ("calls", format!("int f(int x) {{\n    return x\n}}\n\nvoid main() {{\n    var x = {}1{}\n    print(x)\n}}\n", "f(".repeat(n), ")".repeat(n))),
        ("types", format!("void main() {{\n    {}int{} x = null\n}}\n", "List<".repeat(n), ">".repeat(n))),
        ("members", format!("void main() {{\n    var x = a{}\n}}\n", ".b".repeat(n))),
    ];
    for (name, source) in sources {
        let path = work.join(format!("{name}.sg"));
        std::fs::write(&path, &source).unwrap();
        let started = std::time::Instant::now();
        let loaded = sg::load(&path, false).unwrap();
        let error = sg::emit_c_sources(&loaded, true).expect_err("a program nested 100 000 deep is refused");
        assert_eq!(error.first().msg, "this is nested more than 1000 deep", "{name}");
        assert!(started.elapsed() < std::time::Duration::from_secs(10), "{name}: refusing it took {:?}", started.elapsed());
    }
}

/// A function whose values take more than the stack of its thread (choices 1344 and 1345) ends
/// at the guard page below the stack. Without the touching of `sg_probe_stack` its frame was
/// made all at once below the guard, and `smash` wrote into memory that is not this thread's,
/// and the program went on: on Linux the stacks of threads lie next to each other. The large
/// array is in a branch that never runs; C makes the whole frame when the function starts.
#[test]
fn large_frames_touch_their_stack() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("large-frames");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    // `first` starts on a thread of its own, then `second` on the next, whose stack lies below.
    // `second` keeps an array on its stack while `first` calls `victim`.
    let source = "long smash() {\n    var marks = long[8192](4702111234474983745)\n    long sum = 0\n    for m in read marks {\n        sum += m % 7\n    }\n    return sum\n}\n\nlong victim(bool never, int at) {\n    var sum = smash()\n    if never {\n        var big = byte[SIZE]\n        big[at] = 1\n        sum += (long)big[at / 2]\n    }\n    return sum\n}\n\nlong first(Channel<int> go, Sender<int> done, bool never, int at) {\n    _ = go.receive()\n    var result = victim(never, at)\n    _ = done.send(1)\n    return result\n}\n\nlong second(Sender<int> go, Channel<int> done) {\n    var mine = long[400000](1)\n    _ = go.send(1)\n    _ = done.receive()\n    long sum = 0\n    for m in read mine {\n        sum += m\n    }\n    return sum\n}\n\nvoid main(List<string> args) {\n    var go = Channel<int>(1)\n    var done = Channel<int>(1)\n    var goSender = go.sender()\n    var doneSender = done.sender()\n    var a = Task.run(first, go, doneSender, args.length() > 5, (int)args.length() + 100)\n    var b = Task.run(second, goSender, done)\n    var damaged = b.wait()\n    _ = a.wait()\n    print($\"400000 expected, {damaged} found\")\n}\n";
    for (size, ends) in [("16", true), ("10000000", false)] {
        let code = sg::emit_c_sources(&sg::Sources::single(&source.replace("SIZE", size), "frames.sg"), false).unwrap();
        let c_file = work.join(format!("frames{size}.c"));
        std::fs::write(&c_file, code).unwrap();
        let binary = program_at(&work, &format!("frames{size}"));
        // Each task's stack is 8 MB here, as it was before stacks of 1 GB (choice 1821): no frame
        // may be larger than 256 MB (choice 1346), so only a small stack can be jumped over.
        let cc = c_command().args(["-std=c11", "-O2", "-DSG_THREAD_STACK=((size_t)8<<20)", "-o"]).arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
        assert!(cc.status.success(), "{}", String::from_utf8_lossy(&cc.stderr));
        let run = std::process::Command::new(&binary).output().unwrap();
        let said = String::from_utf8_lossy(&run.stdout).into_owned();
        match ends {
            true => assert!(run.status.success() && said.trim() == "400000 expected, 400000 found", "a small frame: {said}{}", String::from_utf8_lossy(&run.stderr)),
            false => assert!(!run.status.success() && said.is_empty(), "a frame of 10 MB on a stack of 8 MB went on: {said}"),
        }
    }
}

/// A value nested a million deep, of each kind of type that holds itself (a list in an enum, a
/// tree of two links, a chain whose link is its first field, `shared`, a map, a `List?`, an
/// array, a `Result`, a chain owned through an interface), is dropped on a stack of 1 MB (choice
/// 2692): past 256 calls of its drops,
/// from a list on the heap. By the recursion alone each of them ended at the guard of the stack.
#[test]
fn deep_values_are_dropped_on_a_small_stack() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("deep-drop");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let source = std::fs::read_to_string(root.join("tests/deep/drop.sg")).unwrap();
    let c_file = work.join("drop.c");
    std::fs::write(&c_file, sg::emit_c(&source, "drop.sg", false).unwrap()).unwrap();
    let binary = program_at(&work, "drop");
    let small = ["-DSG_MAIN_STACK=((size_t)1<<20)", "-DSG_THREAD_STACK=((size_t)1<<20)"];
    let cc = c_command().args(["-std=c11", "-O2"]).args(small).arg("-o").arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
    assert!(cc.status.success(), "{}", String::from_utf8_lossy(&cc.stderr));
    let run = output_within(&mut std::process::Command::new(&binary), "drop");
    let said = String::from_utf8_lossy(&run.stdout).into_owned();
    let expected = "a list in an enum\ntwo links\ndispose 0\ndispose 250000\ndispose 500000\ndispose 750000\na link first\nshared\na map\nan optional list\nan array\na result\ntold 750001\ntold 500001\ntold 250001\ntold 1\nthrough an interface\n";
    assert!(run.status.success() && said == expected, "{said}{}", String::from_utf8_lossy(&run.stderr));
}

/// A frame above the mark of its thread is not touched (choice 1836), and one below it still is: a
/// recursion whose function holds 100 KB in a branch that never runs goes down a stack of 8 MB
/// untouched, and is touched near the bottom, where it ends at the guard and is told as a stack
/// that overflowed. Compiled without `-fstack-clash-protection`, so that only `sg_probe_stack`
/// touches the frames.
#[test]
fn large_frames_are_touched_near_the_bottom() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("large-frames-deep");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    // The work after the call keeps the C compiler from making the recursion a loop.
    let source = "long deep(bool never, int at, int n) {\n    if n == 2000000000 {\n        return 0\n    }\n    long sum = deep(never, at, n + 1)\n    if never {\n        var big = byte[100000]\n        big[at] = 1\n        sum += (long)big[at / 2]\n    }\n    return sum + (long)n\n}\n\nvoid main(List<string> args) {\n    var task = Task.run(deep, args.length() > 5, (int)args.length() + 100, 0)\n    print(task.wait())\n}\n";
    let code = sg::emit_c_sources(&sg::Sources::single(source, "deep.sg"), false).unwrap();
    let c_file = work.join("deep.c");
    std::fs::write(&c_file, code).unwrap();
    let binary = program_at(&work, "deep");
    let cc = c_command().args(["-std=c11", "-O2", "-DSG_THREAD_STACK=((size_t)8<<20)", "-o"]).arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
    assert!(cc.status.success(), "{}", String::from_utf8_lossy(&cc.stderr));
    let run = std::process::Command::new(&binary).output().unwrap();
    let said = String::from_utf8_lossy(&run.stderr).into_owned();
    assert!(!run.status.success() && run.stdout.is_empty(), "a recursion of 100 KB frames on 8 MB ended: {said}");
    assert!(said.contains("panic: stack overflow"), "the overflow was not told: {said}");
}

/// A delay waits about as long as it was asked for, also a short one: fifty delays of one
/// millisecond end well within half a second. A clock that wakes only at the ticks of the
/// system's timer (about 16 ms on Windows, where `Task.delay` takes a timer of high resolution)
/// would take some 800 ms. Each delay waits at least its millisecond.
#[test]
fn short_delays_are_short() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("short-delays");
    std::fs::create_dir_all(&work).unwrap();
    let source = "async void main() {\n    var start = Instant.now()\n    for _ in 0..50 {\n        await Task.delay(1)\n    }\n    var waited = start.elapsed()\n    print(waited)\n    print(waited >= Duration.fromMilliseconds(50))\n    print(waited < Duration.fromMilliseconds(500))\n}\n";
    let code = sg::emit_c_sources(&sg::Sources::single(source, "delays.sg"), false).unwrap();
    let c_file = work.join("delays.c");
    std::fs::write(&c_file, code).unwrap();
    let binary = program_at(&work, "delays");
    let cc = c_command().args(["-std=c11", "-O1", "-o"]).arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
    assert!(cc.status.success(), "{}", String::from_utf8_lossy(&cc.stderr));
    let run = std::process::Command::new(&binary).output().unwrap();
    let said = String::from_utf8_lossy(&run.stdout).into_owned();
    let lines: Vec<&str> = said.lines().collect();
    assert!(run.status.success() && lines.len() == 3, "{said}{}", String::from_utf8_lossy(&run.stderr));
    assert_eq!(lines[1], "true", "fifty delays of 1 ms took {}, less than 50 ms", lines[0]);
    assert_eq!(lines[2], "true", "fifty delays of 1 ms took {}: the clock of delays wakes late", lines[0]);
}

/// On Windows a listener and a datagram socket hold their port alone (`SO_EXCLUSIVEADDRUSE`): one
/// bound to every address of the machine (`":0"`) does not have the port of `127.0.0.1` taken by
/// another socket that asks to share it (`SO_REUSEADDR`), which Windows would otherwise let take it
/// and receive what is sent there, whether the program is interpreted or compiled.
#[cfg(windows)]
#[test]
fn ports_are_held_alone() {
    use std::io::{BufRead, Write};

    #[link(name = "ws2_32")]
    extern "system" {
        fn socket(family: i32, kind: i32, protocol: i32) -> usize;
        fn setsockopt(s: usize, level: i32, name: i32, value: *const u8, len: i32) -> i32;
        fn bind(s: usize, name: *const u8, len: i32) -> i32;
        fn closesocket(s: usize) -> i32;
    }
    // Whether a socket that asks to share the port (`SO_REUSEADDR`) may bind 127.0.0.1:`port`, while
    // another socket has the port on every address.
    let shared_bind = |kind: i32, port: u16| -> bool {
        // Winsock is started by std's first socket.
        drop(std::net::UdpSocket::bind("127.0.0.1:0").unwrap());
        // SAFETY: plain calls of Winsock on a socket made and closed here.
        unsafe {
            let s = socket(2, kind, 0);
            assert_ne!(s, !0, "no socket");
            let one: i32 = 1;
            setsockopt(s, 0xffff, 4, (&one as *const i32).cast(), 4);
            let mut at = [0u8; 16];
            at[0] = 2;
            at[2..4].copy_from_slice(&port.to_be_bytes());
            at[4..8].copy_from_slice(&[127, 0, 0, 1]);
            let bound = bind(s, at.as_ptr(), 16) == 0;
            closesocket(s);
            bound
        }
    };
    // What the check sees: a socket of std, which does not hold its port alone, is taken.
    let plain = std::net::UdpSocket::bind("0.0.0.0:0").unwrap();
    assert!(shared_bind(2, plain.local_addr().unwrap().port()), "a socket that asks to share the port should take one not held alone");
    drop(plain);
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("ports-alone");
    std::fs::create_dir_all(&work).unwrap();
    let source = "Result<void, IoError> main() {\n    var listener = try TcpListener.bind(\":0\")\n    var datagrams = try UdpSocket.bind(\":0\")\n    print(listener.port())\n    print(datagrams.port())\n    try Stdout.flush()\n    var line = \"\"\n    _ = try Stdin.readLine(ref line)\n    return Ok()\n}\n";
    let file = work.join("ports.sg");
    std::fs::write(&file, source).unwrap();
    let code = sg::emit_c_sources(&sg::Sources::single(source, "ports.sg"), false).unwrap();
    let c_file = work.join("ports.c");
    std::fs::write(&c_file, code).unwrap();
    let binary = program_at(&work, "ports");
    let cc = c_command().args(["-std=c11", "-O1", "-o"]).arg(&binary).args(c_input(&c_file)).args(system_libs(&work)).output().unwrap();
    assert!(cc.status.success(), "{}", String::from_utf8_lossy(&cc.stderr));
    let ways = [("interpreted", std::process::Command::new(env!("CARGO_BIN_EXE_sg")).arg(&file).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap()),
        ("compiled", std::process::Command::new(&binary).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap())];
    for (how, mut child) in ways {
        let mut out = std::io::BufReader::new(child.stdout.take().unwrap());
        let mut port = |what: &str| -> u16 {
            let mut line = String::new();
            out.read_line(&mut line).unwrap();
            line.trim().parse().unwrap_or_else(|_| panic!("{how}: no port of the {what}: {line:?}"))
        };
        let (listener, datagrams) = (port("listener"), port("datagram socket"));
        assert!(!shared_bind(1, listener), "{how}: another socket took the port of the listener");
        assert!(!shared_bind(2, datagrams), "{how}: another socket took the port of the datagram socket");
        child.stdin.take().unwrap().write_all(b"\n").unwrap();
        assert!(child.wait().unwrap().success(), "{how}: the program failed");
    }
}

/// `Log` colours the word of the level only when the standard error is a terminal, and not with
/// `NO_COLOR` set or `TERM=dumb` (choice 1455); into a pipe it never does (the golden files). The
/// terminal is a pseudo terminal on Linux and macOS, and a pseudo console on Windows, made by
/// `tests/sender.c show`, which shows what the console shows: there the console writes the
/// colours again in codes of its own, so only that the colour is there is looked at.
#[test]
fn log_colours() {
    const SOURCE: &str = "void main() {\n    Log.info($\"green\")\n    Log.error($\"red\")\n}\n";
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let work = root.join("target").join("log-colours");
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).unwrap();
    let source = work.join("colours.sg");
    std::fs::write(&source, SOURCE).unwrap();
    let binary = build_compiled(SOURCE, "log-colours");
    let terminal = Terminal::new(&work);
    let ways: Vec<(&str, Vec<std::ffi::OsString>)> = vec![("interpreted", vec![env!("CARGO_BIN_EXE_sg").into(), source.into()]), ("compiled", vec![binary.into()])];
    let mut failures = Vec::new();
    for (way, command) in &ways {
        for (setting, coloured) in [(None, true), (Some(("NO_COLOR", "1")), false), (Some(("TERM", "dumb")), false)] {
            let shown = terminal.run(command, setting);
            let seen = coloured_level(&shown, "INFO", "32m") && coloured_level(&shown, "ERROR", "31m");
            let plain = shown.contains("INFO  green") && shown.contains("ERROR red");
            if seen != coloured || (!coloured && !plain) {
                failures.push(format!("{way} with {setting:?}: {shown:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The line of `level` has a colour that ends in `colour` before the word.
fn coloured_level(shown: &str, level: &str, colour: &str) -> bool {
    shown.split(['\r', '\n']).any(|line| line.find(level).is_some_and(|at| line[..at].contains(colour)))
}

#[cfg(unix)]
struct Terminal;

#[cfg(unix)]
impl Terminal {
    fn new(_work: &Path) -> Self {
        Terminal
    }

    /// What `command` wrote to its standard error, a pseudo terminal.
    fn run(&self, command: &[std::ffi::OsString], setting: Option<(&str, &str)>) -> String {
        use std::io::Read;
        use std::os::fd::FromRawFd;
        extern "C" {
            fn posix_openpt(flags: i32) -> i32;
            fn grantpt(fd: i32) -> i32;
            fn unlockpt(fd: i32) -> i32;
            fn ptsname(fd: i32) -> *const std::ffi::c_char;
            fn fcntl(fd: i32, command: i32, ...) -> i32;
        }
        const O_RDWR: i32 = 2;
        const F_SETFL: i32 = 4;
        #[cfg(target_os = "macos")]
        const O_NONBLOCK: i32 = 4;
        #[cfg(not(target_os = "macos"))]
        const O_NONBLOCK: i32 = 0o4000;
        // SAFETY: a new pseudo terminal, whose name is copied at once; the descriptor is owned by
        // the `File` from then on.
        let (mut master, name) = unsafe {
            let fd = posix_openpt(O_RDWR);
            assert!(fd >= 0 && grantpt(fd) == 0 && unlockpt(fd) == 0, "no pseudo terminal");
            let name = std::ffi::CStr::from_ptr(ptsname(fd)).to_str().unwrap().to_string();
            (std::fs::File::from_raw_fd(fd), name)
        };
        let slave = std::fs::OpenOptions::new().read(true).write(true).open(&name).unwrap();
        // Kept open until what was written is read: a terminal whose last end closes may drop
        // what it still holds (macOS).
        let kept = slave.try_clone().unwrap();
        let mut run = std::process::Command::new(&command[0]);
        run.args(&command[1..]).env_remove("NO_COLOR").env("TERM", "xterm");
        if let Some((name, value)) = setting {
            run.env(name, value);
        }
        run.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(slave);
        let mut child = run.spawn().unwrap();
        drop(run);
        // The few lines fit in what the terminal holds: they are read after the program ends.
        child.wait().unwrap();
        // SAFETY: the descriptor of `master`, open.
        unsafe { fcntl(std::os::fd::AsRawFd::as_raw_fd(&master), F_SETFL, O_NONBLOCK) };
        let mut shown = Vec::new();
        let mut buffer = [0u8; 4096];
        while let Ok(n @ 1..) = master.read(&mut buffer) {
            shown.extend_from_slice(&buffer[..n]);
        }
        drop(kept);
        String::from_utf8_lossy(&shown).into_owned()
    }
}

#[cfg(windows)]
struct Terminal {
    sender: PathBuf,
}

#[cfg(windows)]
impl Terminal {
    fn new(work: &Path) -> Self {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let sender = program_at(work, "sender");
        let cc = c_command().arg("-o").arg(&sender).arg(root.join("tests/sender.c")).args(system_libs(work)).output().unwrap();
        assert!(cc.status.success(), "the C compiler rejected the sender:\n{}", String::from_utf8_lossy(&cc.stderr));
        Terminal { sender }
    }

    /// What the pseudo console showed while `command` wrote to it.
    fn run(&self, command: &[std::ffi::OsString], setting: Option<(&str, &str)>) -> String {
        let mut line = std::ffi::OsString::new();
        for part in command {
            line.push("\"");
            line.push(part);
            line.push("\" ");
        }
        let mut run = std::process::Command::new(&self.sender);
        run.arg("show").arg(line).env_remove("NO_COLOR").env_remove("TERM");
        if let Some((name, value)) = setting {
            run.env(name, value);
        }
        let output = run.stdin(std::process::Stdio::null()).output().unwrap();
        String::from_utf8_lossy(&output.stdout).into_owned()
    }
}

/// The modules inside `std` (choices 2964, 2972 to 2976): the table of the compiler (`STD_MODULES`),
/// which holds their files and says which module a type is in (for the hint of 2966), names each
/// folder of `src/std/`, every file of SG in it, and exactly the public types of those files, each
/// file brought by types of its module; and each has its tests in `tests/std/`, but those that
/// were files of `std` itself, tested in `tests/cases` with the rest of it, and `std.internal`,
/// which no program sees (choice 3350), tested through the modules that use it. A module writes
/// `unsafe` as the files of `std` do (choice 2970).
#[test]
fn the_modules_of_std_are_as_the_compiler_says() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join("std");
    let mut folders: Vec<String> = std::fs::read_dir(&root).unwrap().map(|entry| entry.unwrap().path()).filter(|path| path.is_dir()).map(|path| path.file_name().unwrap().to_string_lossy().into_owned()).collect();
    folders.sort();
    let mut listed: Vec<String> = sg::source::STD_MODULES.iter().map(|inner| inner.name.to_string()).collect();
    listed.sort();
    assert_eq!(folders, listed, "the folders of `src/std/` and `STD_MODULES`");
    for inner in sg::source::STD_MODULES {
        let name = inner.name;
        assert_eq!(inner.module, format!("std.{name}"));
        let in_cases = ["files", "os", "hash"].contains(&name);
        let through_others = sg::source::kept_for_std(inner);
        assert_eq!(library_root().join(name).is_dir(), !in_cases && !through_others, "the tests of {name} in `tests/std/`");
        let folder = root.join(name);
        let mut public = Vec::new();
        let mut files = Vec::new();
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_none_or(|ext| ext != "sg") {
                continue;
            }
            files.push(format!("{name}/{}", path.file_name().unwrap().to_string_lossy()));
            let text = std::fs::read_to_string(&path).unwrap();
            for line in text.lines() {
                // `open` or `flags` may stand in front of `union` and `enum`: `public open union DbError`.
                let declared = line.strip_prefix("public open ").or_else(|| line.strip_prefix("public flags ")).map_or(line.to_string(), |rest| format!("public {rest}"));
                let line = declared.as_str();
                let Some(rest) = line.strip_prefix("public struct ").or_else(|| line.strip_prefix("public enum ")).or_else(|| line.strip_prefix("public union ")).or_else(|| line.strip_prefix("public interface ")) else {
                    // What a module gives is its types, seen with no line (choice 2965): a function
                    // at the top would have no name a program could write.
                    assert!(!line.starts_with("public "), "{}: `{line}` is public and no type", path.display());
                    continue;
                };
                public.push(rest.split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string());
            }
        }
        files.sort();
        for (file, _, brought_by) in inner.files {
            // A file read only when a program has two names is brought by a name the compiler
            // gives it then, which no program writes (`#SocketAddress`, choice 3217).
            assert!(!brought_by.is_empty() && brought_by.iter().all(|ty| inner.types.contains(ty) || ty.starts_with('#')), "{file} is brought by types of its module");
        }
        let mut held: Vec<String> = inner.files.iter().map(|(file, _, _)| file.to_string()).collect();
        held.sort();
        assert_eq!(files, held, "the files of `src/std/{name}/` and those `STD_MODULES` holds");
        public.sort();
        let mut types: Vec<String> = inner.types.iter().map(|ty| ty.to_string()).collect();
        types.sort();
        assert_eq!(public, types, "the public types of the module `{}`", inner.module);
    }
    // Every type is seen from every module by its name alone: no two modules give one name, and
    // none gives a name of the language's own module or of a type the compiler has.
    let mut seen = std::collections::HashSet::new();
    for name in sg::source::std_types() {
        assert!(seen.insert(name), "`{name}` is given twice");
    }
    for name in sg::source::STD_MODULES.iter().flat_map(|inner| inner.types.iter().copied()) {
        assert!(seen.insert(name), "`{name}` is given twice");
        assert!(!sg::check::is_language_type(name), "`{name}` is a type the compiler has");
    }
}
