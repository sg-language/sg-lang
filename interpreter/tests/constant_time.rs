//! The time of the code SG writes for cryptography does not depend on a secret (choice 3310):
//! `tests/timing/constant_time.sg` times each operation over inputs of two classes, as dudect
//! does, and says whether the two take the same time. A property of the program built, not of
//! its source: the C compiler is free to turn a mask into a branch, so the program is built the
//! ways a program is, and measured in each.
//!
//! - A release build with `-DSG_NO_HARDWARE`, which finds none of the instructions of the
//!   processor: the AES and the GHASH without tables, on every machine.
//! - A release build as it is: the instructions of ARM64 under SG's GCM, and on x86-64 the proven
//!   assembly, with the comparison of the tags that follows either.
//! - On ARM64 and x86-64 a release build where the code over wide registers does the short texts
//!   measured here too: that of ChaCha20-Poly1305 (`-DSG_CHACHA20_WIDE_FROM=0`, choice 4424), whose
//!   registers on ARM64 are made in C that is not proven, and on x86-64, where the processor has
//!   what it asks for, BoringSSL's of AES-GCM, which is not proven (`-DSG_AES_WIDE_FROM=0`,
//!   choice 4423).
//!
//! Each build first says whether `std` sets the bit of ARM64 for time that does not depend on
//! data (DIT, choice 3363): set where the processor has it, none on x86-64.
//!
//! A debug build is not held to it (choice 3334): compiled without optimisation, every value
//! goes through memory, and a processor is faster there over bytes that are zero whatever the
//! source says (on an M3, 1% over a loop of `^` alone, with no branch in the C).
//!
//! The program measures a leak that is there before anything else, a sum of bytes that stops at
//! the first one that differs, and fails where it sees no difference in it; a difference it
//! finds is measured twice more, with twice the measurements each time, before it is called a
//! leak, and is one from a nanosecond on (choice 4357); a shorter one is written and fails
//! nothing. The builds are measured one after the other: nothing else of this file runs beside a
//! measurement.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The longest a build or a measurement may take: far more than any does (a measurement takes
/// under a second), so one that is still going is stuck, and the test says which.
const LIMIT: std::time::Duration = std::time::Duration::from_secs(300);

/// What `command` wrote and how it ended; past `LIMIT` it is killed, and the test panics.
fn finished(command: &mut Command, label: &str) -> (Option<i32>, String) {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let drain = |pipe: Box<dyn std::io::Read + Send>| {
        std::thread::spawn(move || {
            let mut pipe = pipe;
            let mut bytes = Vec::new();
            let _ = pipe.read_to_end(&mut bytes);
            bytes
        })
    };
    let out = drain(Box::new(child.stdout.take().unwrap()));
    let err = drain(Box::new(child.stderr.take().unwrap()));
    let start = std::time::Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if start.elapsed() >= LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            let written = String::from_utf8_lossy(&out.join().unwrap()).into_owned();
            panic!("{label} is still going after {} seconds; what it wrote:\n{written}", LIMIT.as_secs());
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    let text = format!("{}{}", String::from_utf8_lossy(&out.join().unwrap()), String::from_utf8_lossy(&err.join().unwrap()));
    (status.code(), text)
}

/// Whether the processor has the bit of ARM64 that holds the time of an instruction to the
/// instruction alone (DIT, ARMv8.4), which `std` sets (choice 3363): every Apple processor and
/// every machine of Windows on ARM64 the tests run on; on Linux, where `/proc/cpuinfo` names it.
/// x86-64's bit of the same kind only the operating system can set (choice 3364).
fn dit_expected() -> bool {
    if !cfg!(target_arch = "aarch64") {
        return false;
    }
    if cfg!(target_os = "linux") {
        let info = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        return info.lines().any(|line| line.starts_with("Features") && line.split_whitespace().any(|word| word == "dit"));
    }
    true
}

/// The processor of this machine as the system names it, told with a difference: one may show on one
/// kind of processor alone, and the machines of the workflows are of a dozen kinds.
fn processor() -> String {
    let named = if cfg!(target_os = "linux") {
        std::fs::read_to_string("/proc/cpuinfo").ok().and_then(|info| {
            info.lines().find(|line| line.starts_with("model name")).and_then(|line| line.split_once(": ")).map(|(_, name)| name.to_string())
        })
    } else if cfg!(target_os = "macos") {
        let asked = Command::new("sysctl").args(["-n", "machdep.cpu.brand_string"]).output().ok();
        asked.map(|answer| String::from_utf8_lossy(&answer.stdout).trim().to_string())
    } else {
        std::env::var("PROCESSOR_IDENTIFIER").ok()
    };
    named.filter(|name| !name.is_empty()).unwrap_or_else(|| "a processor the system does not name".to_string())
}

#[test]
fn the_time_does_not_depend_on_a_secret() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Err(error) = sg::cc::compiler() {
        panic!("{error}: the back end cannot be tested");
    }
    let work = root.join("target").join("constant-time");
    std::fs::create_dir_all(&work).unwrap();
    let source = root.join("tests").join("timing").join("constant_time.sg");
    // (the build, the flags of the C compiler)
    let mut builds: Vec<(&str, &[&str])> = vec![("release-no-hardware", &["-DSG_NO_HARDWARE"]), ("release", &[])];
    if cfg!(any(target_arch = "x86_64", target_arch = "aarch64")) {
        builds.push(("release-wide", &["-DSG_AES_WIDE_FROM=0", "-DSG_CHACHA20_WIDE_FROM=0"]));
    }
    let mut failures = Vec::new();
    for (name, flags) in builds {
        let binary = PathBuf::from(sg::cc::program_file(&work.join(name).to_string_lossy()));
        let mut build = Command::new(env!("CARGO_BIN_EXE_sg"));
        build.arg("build").arg(&source).arg("--release").arg("-o").arg(work.join(name));
        if !flags.is_empty() {
            build.arg("--").args(flags);
        }
        let (code, told) = finished(&mut build, &format!("the build of {name}"));
        assert_eq!(code, Some(0), "{name} is not built:\n{told}");
        let (code, written) = finished(&mut Command::new(&binary), name);
        if code != Some(0) || !written.ends_with("the times do not depend on the secrets\n") {
            failures.push(format!("--- {name}\n{written}"));
        }
        let bit = if dit_expected() { "set" } else { "none" };
        let said = format!("the bit of time that does not depend on data: {bit}\n");
        if !written.starts_with(&said) {
            failures.push(format!("--- {name}: the first line should be {said}{written}"));
        }
    }
    assert!(failures.is_empty(), "the time of {} build(s) depends on a secret, on {}:\n{}", failures.len(), processor(), failures.join("\n"));
}
