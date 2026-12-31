//! A program whose C library is musl, linked into it (choices 4595 to 4597): what SG has in place of the parts of musl that are
//! slow or are not there, and that such a program does what one with glibc does.
//!
//! The functions for memory and the large blocks (`src/runtime/musl_memory.h`) are held to plain loops by `musl_memory.c`, on Linux
//! and macOS alike. Whole programs are built with `musl-gcc`, where it is installed (Debian's `musl-tools`; the CI has it), and beside
//! it for glibc, and must write the same and end the same.

#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// The longest a build or a program may take, far more than any does.
const LIMIT: std::time::Duration = std::time::Duration::from_secs(120);

/// What `command` wrote and how it ended; past `LIMIT` it is killed, and the test fails and names it.
fn finished(command: &mut Command) -> Output {
    use std::io::Read;
    let label = format!("{command:?}");
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap_or_else(|error| panic!("{label}: {error}"));
    let read = |pipe: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let (mut pipe, mut bytes) = (pipe, Vec::new());
            let _ = pipe.read_to_end(&mut bytes);
            bytes
        })
    };
    let (out, err) = (read(Box::new(child.stdout.take().unwrap())), read(Box::new(child.stderr.take().unwrap())));
    let start = std::time::Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() > LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{label} did not end within {} s", LIMIT.as_secs());
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    Output { status, stdout: out.join().unwrap(), stderr: err.join().unwrap() }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A folder of its own for each test, made new.
fn work(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("musl").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// `musl_memory.c`, compiled by `compiler` with `flags`, says that all is right.
fn memory_is_right(compiler: &std::ffi::OsStr, flags: &[&str], made: &Path) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("musl_memory.c");
    let built = finished(Command::new(compiler).args(["-std=c11", "-D_GNU_SOURCE", "-Wall", "-Wextra", "-Werror"]).args(flags).arg("-o").arg(made).arg(source).arg("-pthread"));
    assert!(built.status.success(), "{compiler:?} {flags:?}: {}", text(&built.stderr));
    let run = finished(&mut Command::new(made));
    assert!(run.status.success() && run.stdout == b"right\n", "{compiler:?} {flags:?}: {:?} {}{}", run.status, text(&run.stdout), text(&run.stderr));
}

/// With the compiler of the system, as a release build has them and as hard as it can.
#[test]
fn the_memory_beside_musl_is_right() {
    let dir = work("the_memory_beside_musl_is_right");
    let Ok(compiler) = sg::cc::compiler() else {
        eprintln!("no C compiler found: the memory beside musl is not tested");
        return;
    };
    std::thread::scope(|scope| {
        for (at, flags) in [&["-O2"][..], &["-O3"], &["-O1", "-fsanitize=undefined", "-fno-sanitize-recover=undefined"]].into_iter().enumerate() {
            let (compiler, made) = (std::ffi::OsStr::new(&compiler), dir.join(format!("memory{at}")));
            scope.spawn(move || memory_is_right(compiler, flags, &made));
        }
    });
}

#[cfg(target_os = "linux")]
mod programs {
    use super::*;

    /// `musl-gcc`, asked to link for a program with nothing outside it, as a script in `dir` that `CC` can name: `sg build` takes
    /// neither flag from the command line. `--eh-frame-hdr` gives the unwinder its tables, which `musl-gcc` does not ask the linker for.
    fn musl(dir: &Path) -> Option<PathBuf> {
        use std::os::unix::fs::PermissionsExt;
        if !std::env::split_paths(&std::env::var_os("PATH")?).any(|folder| folder.join("musl-gcc").is_file()) {
            eprintln!("no musl-gcc: no program is linked with musl");
            return None;
        }
        let script = dir.join("cc");
        std::fs::write(&script, "#!/bin/sh\nexec musl-gcc \"$@\" -static-pie -Wl,--eh-frame-hdr\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        Some(script)
    }

    /// `program` built with musl and without, both in `dir`.
    fn both(dir: &Path, program: &Path, flags: &[&str], script: &Path) -> [PathBuf; 2] {
        let build = |name: &str, compiler: Option<&Path>| {
            let made = dir.join(name);
            let mut command = Command::new(env!("CARGO_BIN_EXE_sg"));
            command.arg("build").arg(program).args(flags).arg("-o").arg(&made).current_dir(dir);
            if let Some(compiler) = compiler {
                command.env("CC", compiler);
            }
            let built = finished(&mut command);
            assert!(built.status.success(), "{} {flags:?} for {name}: {}", program.display(), text(&built.stderr));
            made
        };
        std::thread::scope(|scope| {
            let with = scope.spawn(|| build("with-musl", Some(script)));
            let without = build("with-glibc", None);
            [with.join().unwrap(), without]
        })
    }

    fn has(program: &Path, name: &str) -> bool {
        std::fs::read(program).unwrap().windows(name.len()).any(|part| part == name.as_bytes())
    }

    /// Lists, maps and texts long enough to be copied and compared in every way, a list that grows past the size from which its block is
    /// a large one, and blocks of four threads at once.
    const MEMORY: &str = r#"
string word(long number) {
    var made = $"{number}".toString()
    while made.length() < number % 300 {
        made.write($"-{number}")
    }
    return made
}

long grown(long seed) {
    var numbers = List<long>()
    for i in 0..300000 {
        numbers.add(seed + i)
    }
    for i in 0..200 {
        numbers.insert((nint)(i * 1000), -i)
    }
    for i in 0..100 {
        _ = numbers.removeAt((nint)(i * 1500))
    }
    var other = numbers.clone()
    other.add(7)
    long sum = 0
    for n in other {
        sum = (sum * 31 + n) % 1000000007
    }
    return sum
}

async void main() {
    var words = List<string>()
    var seen = HashMap<string, long>()
    for i in 0..3000 {
        words.add(word(i * 7919 % 3001))
        seen.add(word(i), i)
    }
    words.sort()
    long found = 0
    for i in 0..words.length() {
        found = (found * 31 + (seen.get(words[i]) ?? -1)) % 1000000007
    }
    print(found)
    var all = ""
    for w in words {
        all.write(w)
    }
    print(all.length())
    print(all.indexOf("2999-2999") ?? -1)
    print(all.replaceAll("99", "+").length())
    var jobs = List<Task<long>>()
    for i in 0..4 {
        jobs.add(Task.run(grown, i))
    }
    for sum in await Task.whenAll(jobs) {
        print(sum)
    }
    for i in 0..5 {
        print(grown(i))
    }
}
"#;

    /// In a debug build and in a release build, which has mimalloc and SG's own functions for memory: were those not compiled, `sg` would
    /// fall back on musl's `malloc` and say nothing.
    #[test]
    fn a_program_with_musl_does_the_same() {
        let dir = work("a_program_with_musl_does_the_same");
        let Some(script) = musl(&dir) else { return };
        let cases = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("cases");
        std::fs::write(dir.join("memory.sg"), MEMORY).unwrap();
        // A panic of a task of a group unwinds its frames, which asks the C library for their tables; `File.move` without
        // `replace` is a call that musl before 1.2.5 does not have.
        let programs = [dir.join("memory.sg"), cases.join("panic_task_group_alone.sg"), cases.join("ok_files.sg")];
        std::thread::scope(|scope| {
            for program in &programs {
                for flags in [&[][..], &["--release"]] {
                    let (dir, script) = (&dir, &script);
                    scope.spawn(move || {
                        let name = program.file_stem().unwrap().to_str().unwrap();
                        let dir = dir.join(format!("{name}{}", flags.concat()));
                        std::fs::create_dir_all(&dir).unwrap();
                        let made = both(&dir, program, flags, script);
                        assert!(!has(&made[0], "libc.so") && has(&made[1], "libc.so"), "{name}: which C library is linked");
                        if name == "memory" && !flags.is_empty() {
                            assert!(has(&made[0], "sg_large_new") && has(&made[0], "sg_copy_long"), "SG's own memory is not in the program");
                            assert!(!has(&made[1], "sg_large_new") && !has(&made[1], "sg_copy_long"), "a program with glibc has the memory for musl");
                        }
                        let [with, without] = made.map(|program| {
                            let files = dir.join("files");
                            let _ = std::fs::remove_dir_all(&files);
                            std::fs::create_dir(&files).unwrap();
                            let run = finished(Command::new(&program).arg(&files).current_dir(&dir));
                            (run.status.code(), text(&run.stdout), text(&run.stderr))
                        });
                        assert_eq!(with, without, "{name} {flags:?}");
                        assert!(with.0 == Some(i32::from(name.starts_with("panic"))), "{name} {flags:?}: {with:?}");
                    });
                }
            }
        });
    }

    /// `main` runs on the first thread, on a stack of its own size (choice 4596): the program has one thread, goes as deep as with glibc, and
    /// is told where its stack ends.
    #[test]
    fn main_has_the_first_thread() {
        let dir = work("main_has_the_first_thread");
        let Some(script) = musl(&dir) else { return };
        std::fs::write(
            dir.join("deep.sg"),
            "long down(long left) {\n    if left == 0 {\n        return 0\n    }\n    return down(left - 1) + left % 3\n}\n\nlong forever(long at) {\n    return forever(at + 1) + at\n}\n\nResult<void, IoError> main(List<string> args) {\n    var status = try File.readText(\"/proc/self/status\")\n    for line in status.split(\"\\n\") {\n        if line.startsWith(\"Threads:\") {\n            print(line)\n        }\n    }\n    print(down(2000000))\n    if args.length() > 0 {\n        print(forever(1))\n    }\n    return Ok()\n}\n",
        )
        .unwrap();
        let made = both(&dir, &dir.join("deep.sg"), &[], &script);
        let run = |program: &Path, words: &[&str]| {
            let run = finished(Command::new(program).args(words));
            (run.status.code(), text(&run.stdout), text(&run.stderr))
        };
        let with = run(&made[0], &[]);
        assert_eq!(with, (Some(0), "Threads:\t1\n2000001\n".to_owned(), String::new()));
        assert_eq!(with, run(&made[1], &[]));
        let with = run(&made[0], &["forever"]);
        assert!(with.0 != Some(0) && with.2.contains("stack"), "{with:?}");
        assert_eq!(with, run(&made[1], &["forever"]));
    }

    /// The functions for memory as `musl-gcc` compiles them, linked with musl.
    #[test]
    fn the_memory_is_right_with_musl() {
        let dir = work("the_memory_is_right_with_musl");
        let Some(script) = musl(&dir) else { return };
        memory_is_right(script.as_os_str(), &["-O2"], &dir.join("memory"));
    }
}
