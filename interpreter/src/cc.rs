//! The C compiler a program is built with, and what it is given on each system besides the C:
//! on Linux and macOS the one `CC` names, else the system's `cc`, with C's math library and threads; on Windows Clang with
//! LLVM's linker, C's library linked into the program (`/MT`), a stack of 8 MB for the main thread
//! and a manifest (see `MANIFEST`). The back end's tests build with the same.

use std::path::Path;

/// Where LLVM's installer puts Clang on Windows.
#[cfg(windows)]
const LLVM_CLANG: &str = r"C:\Program Files\LLVM\bin\clang.exe";

/// The C compiler: the one `CC` names, as C's builds have it (1533); else `cc` on Linux and macOS,
/// and on Windows `clang` on the `PATH`, else the one LLVM's installer puts in its folder; none of
/// them is an error that says what to install.
pub fn compiler() -> Result<String, String> {
    if let Some(cc) = std::env::var("CC").ok().filter(|cc| !cc.is_empty()) {
        return Ok(cc);
    }
    #[cfg(windows)]
    {
        if std::process::Command::new("clang").arg("--version").output().is_ok_and(|out| out.status.success()) {
            return Ok("clang".to_string());
        }
        if Path::new(LLVM_CLANG).exists() {
            return Ok(LLVM_CLANG.to_string());
        }
        Err("no C compiler: sg builds through Clang\n  hint: install LLVM (`winget install LLVM.LLVM`) and the Build Tools of Visual Studio with the workload of C++ for the desktop (`winget install Microsoft.VisualStudio.2022.BuildTools`), or name a Clang in `CC`".to_string())
    }
    #[cfg(not(windows))]
    Ok("cc".to_string())
}

/// What `sg build` makes of a flag of C given after `--` (choice 1937): most go on as they are,
/// unknown ones too; some go on with a warning, said on every build; some are refused, because sg
/// owns what they change.
#[derive(Debug, PartialEq)]
pub enum Judged {
    /// The warnings, one line each, without `warning: `.
    Given(Vec<String>),
    /// The error, without `error: `.
    Refused(String),
}

/// The first flag of C that takes away the registers of SIMD, where a `vector` lives (choice
/// 2417): a kernel's code is often built so, since the kernel does not keep those registers.
pub fn no_simd_flag(flags: &[String]) -> Option<&str> {
    const NO_SIMD: &[&str] = &["-mgeneral-regs-only", "-mno-sse", "-mno-sse2", "-msoft-float", "-mfloat-abi=soft"];
    flags.iter().map(String::as_str).find(|flag| NO_SIMD.contains(flag))
}

/// The flags of C after `--` judged together, so that a flag and the word after it (`-D SG_X`,
/// `-z execstack`, `-Xlinker execstack`) are seen as one.
pub fn judge_flags(flags: &[String]) -> Judged {
    const FRACTIONS: &[&str] = &[
        "-ffast-math",
        "-Ofast",
        "-ffp-contract=fast",
        "-ffp-contract=on",
        "-ffp-contract=fast-honor-pragmas",
        "-funsafe-math-optimizations",
        "-ffinite-math-only",
        "-fno-signed-zeros",
        "-freciprocal-math",
        "-fassociative-math",
        "-mfpmath=387",
    ];
    const LAYOUT: &[&str] = &["-m16", "-m32", "-mx32", "-fshort-enums", "-fshort-wchar", "-funsigned-char", "-fsigned-char"];
    let mut warnings = Vec::new();
    let mut words = flags.iter().map(String::as_str).peekable();
    while let Some(flag) = words.next() {
        let refused = match flag {
            _ if flag.starts_with("-o") => Some("the output is sg's to name: write -o before `--`"),
            "-c" => Some("what is made is sg's to say: a program, --test, --library, --shared or --freestanding"),
            "-S" | "-E" => Some("`sg emit-c` prints the C"),
            _ if flag.starts_with("-x") => Some("the input is the C that sg writes"),
            _ if flag.starts_with("-std=") => Some("the C that sg writes is C11"),
            "-shared" => Some("a shared library is built with --shared"),
            "-static" | "-static-pie" => Some("a program links the system's C library when it starts; a static program is not built yet"),
            "--target" | "-target" => Some("the machine is named with --target before `--`, with --freestanding"),
            _ if flag.starts_with("--target=") => Some("the machine is named with --target before `--`, with --freestanding"),
            _ if LAYOUT.contains(&flag) || flag == "-fpack-struct" || flag.starts_with("-fpack-struct=") => {
                Some("it changes the size or the layout of C's types, which the C that sg writes, and the libraries it calls, are written for")
            }
            _ => None,
        };
        if let Some(why) = refused {
            return Judged::Refused(format!("{flag} in the C flags: {why}"));
        }
        if FRACTIONS.contains(&flag) {
            warnings.push(format!("{flag}: fractional results may differ from the interpreter's and between machines"));
        } else if flag == "-fno-stack-clash-protection" {
            warnings.push(format!("{flag}: a function with a large frame may start below its stack, in the memory of another thread"));
        }
        // What the linker is told: after `-Wl,` split at the commas, or the word after `-z` or
        // `-Xlinker`.
        let linker: Vec<&str> = match flag {
            "-z" | "-Xlinker" => words.peek().map(|word| vec![*word]).unwrap_or_default(),
            _ if flag.starts_with("-Wl,") => flag["-Wl,".len()..].split(',').collect(),
            _ if flag.starts_with("-z") => vec![&flag[2..]],
            _ => Vec::new(),
        };
        let shown = match flag {
            "-z" | "-Xlinker" => format!("{flag} {}", words.peek().copied().unwrap_or_default()),
            _ => flag.to_string(),
        };
        for word in linker {
            match word.trim_start_matches("-z") {
                "execstack" => warnings.push(format!("{shown}: the stack becomes executable, which takes away a guard against code written into it")),
                "norelro" => warnings.push(format!("{shown}: the tables of the linker stay writable, which takes away a guard against their being overwritten")),
                _ => {}
            }
        }
        // A setting of SG's runtime, as `-DSG_THREAD_STACK=...`.
        let name = match flag {
            "-D" | "-U" => words.peek().copied(),
            _ if flag.starts_with("-D") || flag.starts_with("-U") => Some(&flag[2..]),
            _ => None,
        };
        if let Some(name) = name.filter(|name| name.starts_with("SG_")) {
            let shown = if flag.len() == 2 { format!("{flag} {name}") } else { flag.to_string() };
            warnings.push(format!("{shown}: it changes a setting of SG's runtime, which is not a promise and may change from one version to the next"));
        }
    }
    Judged::Given(warnings)
}

/// The C compiler as a message names it: `cc`, or on Windows `clang` whatever folder it is in.
pub fn shown(compiler: &str) -> String {
    Path::new(compiler).file_stem().map_or_else(|| compiler.to_string(), |stem| stem.to_string_lossy().into_owned())
}

/// Whether the C compiler is known to be Clang without asking it: one whose name says so (the
/// one of Windows always does), or the `cc` of macOS, which is Apple's Clang.
pub fn is_clang(compiler: &str) -> bool {
    shown(compiler).contains("clang") || (cfg!(target_os = "macos") && compiler == "cc")
}

/// What a debug build compiled by Clang is given besides: no GlobalISel, which Clang uses at
/// `-O0` on Arm and whose time grows with the square of a large function, a thousand lines of
/// `print` 9 s against 1 s (choice 2594). The code is the one Clang makes at `-O0` on x86.
/// GCC knows no such flag, so it is given only to a compiler known to be Clang.
pub fn debug_flags(compiler: &str) -> Vec<String> {
    if is_clang(compiler) { vec!["-fno-global-isel".to_string()] } else { Vec::new() }
}

/// The C compiler as a message names it, when it is not known which one was found.
pub fn shown_here() -> String {
    compiler().map_or_else(|_| if cfg!(windows) { "clang".to_string() } else { "cc".to_string() }, |compiler| shown(&compiler))
}

/// What the C compiler is given for a program with a `TaskGroup`, which unwinds a panic under one
/// through the frames, each dropping what it holds (choice 2623): the tables of the unwinder and
/// the code of C's `cleanup`. Windows runs `cleanup` as a structured exception unwinds only with
/// `-fasync-exceptions`.
pub fn unwind_flags() -> Vec<String> {
    let mut flags = vec!["-fexceptions".to_string()];
    if cfg!(windows) {
        flags.push("-fasync-exceptions".to_string());
    }
    flags
}

/// What the C compiler is given before the C file: on Windows LLVM's linker, and C's library
/// linked into the program, so that it needs nothing installed to run. A debug build carries
/// what a debugger reads, with the lines of SG the C names (choice 1943): inside the program on
/// Linux, beside it on macOS (`x.dSYM`, which the C compiler makes) and on Windows (`x.pdb`).
/// A program that unwinds a panic (`unwinds`, see `emit_c::unwinds_in`) carries the tables of the
/// unwinder.
pub fn compile_flags(debug: bool, unwinds: bool) -> Vec<String> {
    let mut flags = Vec::new();
    // A frame larger than the page the system leaves free below a stack is touched page by
    // page as it is made: without that a function with a large local value starts below its
    // stack, in the memory of another thread, and writes there. GCC and Clang do it on Linux;
    // on Windows the compiler does it for every frame larger than a page (`__chkstk`).
    if cfg!(target_os = "linux") {
        flags.push("-fstack-clash-protection".to_string());
    }
    if cfg!(windows) {
        flags.extend(["-fuse-ld=lld", "-fms-runtime-lib=static"].map(String::from));
    }
    if unwinds {
        flags.extend(unwind_flags());
    }
    // The columns would be those of the C, which the line of SG does not have.
    if debug {
        flags.extend(["-g", "-gno-column-info"].map(String::from));
    }
    flags
}

/// The manifest every program carries on Windows: C's functions take and give text as UTF-8
/// (from Windows 10 1903), a path may be longer than 260 characters, and the program is one of
/// Windows 10 and 11. The interpreter carries it too (`build.rs`), so that C it calls reads a
/// path as compiled code does.
pub const MANIFEST: &str = include_str!("sg.manifest");

/// What the C compiler is given after the C file to link a program: C's math library and threads
/// on Linux and macOS. On Windows the manifest, written into `work`; 8 MB of stack for the main
/// thread, as Linux and macOS give it; and the libraries a program loads are looked for only in
/// its own folder and in the system's, never in the folder it is started in.
pub fn link_flags(work: &Path) -> std::io::Result<Vec<String>> {
    if !cfg!(windows) {
        return Ok(vec!["-lm".to_string(), "-pthread".to_string()]);
    }
    let manifest = work.join("sg.manifest");
    if std::fs::read_to_string(&manifest).ok().as_deref() != Some(MANIFEST) {
        std::fs::write(&manifest, MANIFEST)?;
    }
    Ok(vec![
        "-Wl,/STACK:8388608".to_string(),
        "-Wl,/MANIFEST:EMBED".to_string(),
        // Given whole: a comma in the temporary folder would end it after `-Wl,`.
        "-Xlinker".to_string(),
        format!("/MANIFESTINPUT:{}", manifest.display()),
        "-Wl,/MANIFESTUAC:NO".to_string(),
        "-Wl,/DEPENDENTLOADFLAG:0x1000".to_string(),
    ])
}

/// A folder of its own for what a build makes on the way (the C, the object of a library, the
/// manifest, the program of compiled tests): new, in the temporary folder, opened only by this
/// user, and at a name no one could guess (choice 1333). Removed when the build is done.
pub struct Work(std::path::PathBuf);

impl Work {
    pub fn new() -> std::io::Result<Self> {
        crate::sys::private_dir().map(Work)
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// What makes a static library of an object: `ar` on Linux and macOS; on Windows LLVM's
/// `llvm-lib`, from the folder of the C compiler when it is named with one, else from `PATH`.
pub fn archive(out: &Path, object: &Path) -> std::process::Command {
    if !cfg!(windows) {
        let mut ar = std::process::Command::new("ar");
        ar.arg("rcs").arg(out).arg(object);
        return ar;
    }
    let lib = compiler()
        .ok()
        .and_then(|cc| Path::new(&cc).parent().filter(|dir| !dir.as_os_str().is_empty()).map(|dir| dir.join("llvm-lib.exe")))
        .filter(|lib| lib.exists())
        .map_or_else(|| "llvm-lib".into(), |lib| lib.into_os_string());
    let mut made = std::process::Command::new(lib);
    made.arg("/nologo").arg(format!("/out:{}", out.display())).arg(object);
    made
}

/// `bytes` written as the file `path`: into a file made new beside it and put in its place, so
/// that a link at `path` is replaced and not followed, and the file is never half written
/// (choice 2605, as `sg add` writes `sg.lock`, 1591).
pub fn write_new(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let folder = path.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let new = folder.join(format!(".{name}.{}-{}.new", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed)));
    let written = std::fs::OpenOptions::new().write(true).create_new(true).open(&new).and_then(|mut file| file.write_all(bytes));
    if let Err(error) = written.and_then(|()| std::fs::rename(&new, path)) {
        let _ = std::fs::remove_file(&new);
        return Err(error);
    }
    Ok(())
}

/// A word of a command that sg prints for the user to run, as a shell reads it back (choice 2605):
/// as it is when it holds only what no shell takes for something else, else in single quotes,
/// a quote in it written as the shell of the system writes it (`'\''`, and `''` in PowerShell).
pub fn shell_word(word: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "-_./=:,+@%".contains(c) || (cfg!(windows) && c == '\\');
    if !word.is_empty() && word.chars().all(plain) {
        return word.to_string();
    }
    format!("'{}'", word.replace('\'', if cfg!(windows) { "''" } else { r"'\''" }))
}

/// How long an object of the C of `std` is kept in the cache after it was last used.
const APART_KEPT: std::time::Duration = std::time::Duration::from_secs(30 * 24 * 60 * 60);

/// The C files of `std` that the C `code` of a program carries (those of HACL\* and fiat-crypto),
/// compiled apart (choice 3519): `cc`, the whole command that builds the program, is given
/// `-DSG_STD_C_APART` and an object of them, which the cache keeps for the compiler, its flags
/// and the text, so that the next program built with the same flags does not compile them
/// again. `Ok(false)` when the program carries none. On an error `cc` is as it was, and builds
/// them in the program, as the C has them.
pub fn apart(cc: &mut std::process::Command, code: &str) -> Result<bool, String> {
    use crate::emit_c::{STD_C_BEGIN, STD_C_END};
    let Some((_, after)) = code.split_once(STD_C_BEGIN) else { return Ok(false) };
    let Some((text, _)) = after.split_once(STD_C_END) else { return Ok(false) };
    let compiler = cc.get_program().to_owned();
    let flags = compile_only(cc.get_args());
    let source = format!("#if defined(__linux__) && !defined(_GNU_SOURCE)\n#define _GNU_SOURCE\n#endif\n{text}");
    let mut sum = crate::sha256::Sha256::default();
    for part in std::iter::once(compiler.as_os_str()).chain(flags.iter().map(|flag| flag.as_os_str())) {
        sum.update(part.as_encoded_bytes());
        sum.update(&[0]);
    }
    sum.update(identity(&compiler)?.as_bytes());
    sum.update(&[0]);
    sum.update(source.as_bytes());
    let key = crate::sha256::hex(&sum.finish()[..16]);
    // An object others could write would be code of theirs in the program: the folder is the
    // user's alone, as the cache of packages is (choice 2648).
    let folder = crate::fetch::made_cache()?.join("c");
    crate::sys::make_own(&folder).map_err(|error| format!("cannot make {}: {error}", folder.display()))?;
    if let Some(why) = crate::sys::not_own(&folder) {
        return Err(format!("the folder {} {why}", folder.display()));
    }
    let object = folder.join(format!("{key}.o"));
    // The C beside the object, where a debugger finds the lines it names. Its time is when the
    // object was last used, which `prune` reads: the object itself is left as it was made, since
    // on macOS the linker writes its time into the map of the program's debugging information,
    // and `dsymutil` leaves out an object whose time has moved since, with a warning, as another
    // build that used it at the same time would move it.
    let c_file = folder.join(format!("{key}.c"));
    // One build at a time makes the object of a key in this process; the tests build many
    // programs at once.
    let busy = {
        static BUSY: std::sync::Mutex<std::collections::BTreeMap<String, std::sync::Arc<std::sync::Mutex<()>>>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
        BUSY.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).entry(key.clone()).or_default().clone()
    };
    let _held = busy.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let used = object.is_file() && std::fs::File::options().write(true).open(&c_file).and_then(|file| file.set_modified(std::time::SystemTime::now())).is_ok();
    if !used {
        write_new(&c_file, source.as_bytes()).map_err(|error| format!("cannot write {}: {error}", c_file.display()))?;
        static COUNT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let made = folder.join(format!(".{key}.{}-{}.o", std::process::id(), COUNT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
        let output = std::process::Command::new(&compiler).args(&flags).arg("-c").arg("-o").arg(&made).arg(&c_file).stdin(std::process::Stdio::null()).output();
        let built = match output {
            Ok(output) if output.status.success() => place(&made, &object),
            Ok(output) => Err(format!("the C files of `std` could not be compiled apart: {}", String::from_utf8_lossy(&output.stderr).lines().take(12).collect::<Vec<_>>().join("\n"))),
            Err(error) => Err(format!("the C compiler could not be run: {error}")),
        };
        if built.is_err() {
            let _ = std::fs::remove_file(&made);
        }
        built?;
        prune(&folder);
    }
    cc.arg("-DSG_STD_C_APART").arg(&object);
    Ok(true)
}

/// The flags of a command that builds a program that also compile a file alone: none that
/// names the output, a file or what is only the linker's, which the C compiler would say it did
/// not use.
fn compile_only<'a>(args: impl Iterator<Item = &'a std::ffi::OsStr>) -> Vec<std::ffi::OsString> {
    let mut flags = Vec::new();
    let mut skip = false;
    for arg in args {
        if std::mem::take(&mut skip) {
            continue;
        }
        let text = arg.to_string_lossy();
        match &*text {
            "-o" | "-Xlinker" => skip = true,
            _ if !text.starts_with('-') => {}
            _ if ["-l", "-L", "-Wl,", "-fuse-ld="].iter().any(|start| text.starts_with(start)) => {}
            _ => flags.push(arg.to_owned()),
        }
    }
    flags
}

/// What the C compiler says it is (`--version`), asked once in a process.
fn identity(compiler: &std::ffi::OsStr) -> Result<String, String> {
    static KNOWN: std::sync::Mutex<std::collections::BTreeMap<std::ffi::OsString, String>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
    let mut known = KNOWN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(said) = known.get(compiler) {
        return Ok(said.clone());
    }
    let output = std::process::Command::new(compiler).arg("--version").stdin(std::process::Stdio::null()).output().map_err(|error| format!("the C compiler could not be run: {error}"))?;
    let said = String::from_utf8_lossy(&output.stdout).into_owned();
    known.insert(compiler.to_owned(), said.clone());
    Ok(said)
}

/// Puts an object made under another name at `object`, unless another build, of another process,
/// put one there first: that one is left as it is, since the same C made it and a build may be
/// linking it.
fn place(made: &Path, object: &Path) -> Result<(), String> {
    match std::fs::hard_link(made, object) {
        Ok(()) => {
            let _ = std::fs::remove_file(made);
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let _ = std::fs::remove_file(made);
            Ok(())
        }
        Err(_) => std::fs::rename(made, object).map_err(|error| format!("cannot write {}: {error}", object.display())),
    }
}

/// The objects of the cache not used for `APART_KEPT`, by the time of the C beside each, and their
/// C, removed.
fn prune(folder: &Path) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    let now = std::time::SystemTime::now();
    for entry in entries.flatten() {
        let path = entry.path();
        let used = std::fs::metadata(path.with_extension("c")).or_else(|_| entry.metadata()).and_then(|meta| meta.modified());
        let old = used.is_ok_and(|modified| now.duration_since(modified).is_ok_and(|age| age > APART_KEPT));
        if old && path.extension().is_some_and(|extension| extension == "o") {
            let _ = std::fs::remove_file(path.with_extension("c"));
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// The file of a program: on Windows with `.exe` when the name has no extension.
pub fn program_file(out: &str) -> String {
    if cfg!(windows) && Path::new(out).extension().is_none() {
        return format!("{out}.exe");
    }
    out.to_string()
}

#[cfg(test)]
mod tests {
    use super::{compile_only, debug_flags, is_clang, judge_flags, shell_word, Judged};

    /// Choice 3519: the C files of `std` are compiled apart with the flags of the build that
    /// compile, and without the output, the files and what only the linker reads.
    #[test]
    fn the_c_of_std_is_compiled_with_the_flags_that_compile() {
        let words = ["-std=c11", "-O1", "-fsanitize=address,undefined", "-DSG_POOL_MOST=2", "-o", "program", "program.c", "-fuse-ld=lld", "-L/opt/lib", "-lcurl", "-Wl,-z,nodelete", "-Xlinker", "/MANIFESTINPUT:x", "-pthread", "-g"];
        let kept = compile_only(words.iter().map(std::ffi::OsStr::new));
        assert_eq!(kept, ["-std=c11", "-O1", "-fsanitize=address,undefined", "-DSG_POOL_MOST=2", "-pthread", "-g"].map(std::ffi::OsString::from));
    }

    /// Choice 2594: a debug build is given `-fno-global-isel` only by a compiler known to be
    /// Clang, since GCC refuses the flag.
    #[test]
    fn only_clang_is_told_to_leave_global_isel() {
        for compiler in ["clang", "clang-19", "/usr/bin/clang", "aarch64-linux-gnu-clang", r"C:\Program Files\LLVM\bin\clang.exe"] {
            assert!(is_clang(compiler), "{compiler}");
            assert_eq!(debug_flags(compiler), ["-fno-global-isel"]);
        }
        for compiler in ["gcc", "gcc-14", "/usr/bin/x86_64-linux-gnu-gcc", "tcc"] {
            assert!(!is_clang(compiler), "{compiler}");
            assert!(debug_flags(compiler).is_empty());
        }
        assert_eq!(is_clang("cc"), cfg!(target_os = "macos"));
    }

    fn judged(flags: &[&str]) -> Judged {
        judge_flags(&flags.iter().map(|flag| flag.to_string()).collect::<Vec<_>>())
    }

    /// Choice 1937: the three kinds of flags of C after `--`.
    #[test]
    fn flags_of_c_are_given_warned_or_refused() {
        // Given quietly, the unknown ones too.
        for flags in [&["-O3", "-march=native", "-flto", "-g", "-s", "-fsanitize=address", "-fno-omit-frame-pointer", "-DFAST", "-Iinclude", "-lz", "-Wl,--as-needed", "-mabi=lp64d", "-fno-such-flag"][..], &["-D", "NAME"], &["-z", "now"]] {
            assert_eq!(judged(flags), Judged::Given(Vec::new()), "{flags:?}");
        }
        // Given, with a warning each.
        for (flags, said) in [
            (&["-ffast-math"][..], "-ffast-math: fractional results"),
            (&["-Ofast"], "-Ofast: fractional"),
            (&["-ffp-contract=fast"], "-ffp-contract=fast: fractional"),
            (&["-mfpmath=387"], "-mfpmath=387: fractional"),
            (&["-fno-stack-clash-protection"], "-fno-stack-clash-protection: a function with a large frame"),
            (&["-Wl,-z,execstack"], "-Wl,-z,execstack: the stack becomes executable"),
            (&["-Wl,-znorelro"], "-Wl,-znorelro: the tables of the linker stay writable"),
            (&["-z", "execstack"], "-z execstack: the stack becomes executable"),
            (&["-Xlinker", "norelro"], "-Xlinker norelro: the tables"),
            (&["-DSG_THREAD_STACK=1"], "-DSG_THREAD_STACK=1: it changes a setting of SG's runtime"),
            (&["-D", "SG_COUNT=0"], "-D SG_COUNT=0: it changes a setting"),
            (&["-USG_SYNC"], "-USG_SYNC: it changes a setting"),
        ] {
            match judged(flags) {
                Judged::Given(warnings) => assert!(warnings.len() == 1 && warnings[0].starts_with(said), "{flags:?}: {warnings:?}"),
                refused => panic!("{flags:?}: {refused:?}"),
            }
        }
        // Refused: what sg owns, and the layout of C's types.
        for flag in ["-o", "-ofile", "-c", "-S", "-E", "-x", "-xc", "-std=c99", "-shared", "-static", "-static-pie", "--target", "-target", "--target=x86_64-linux-gnu", "-m32", "-mx32", "-fshort-enums", "-fpack-struct", "-fpack-struct=1", "-fshort-wchar", "-funsigned-char", "-fsigned-char"] {
            match judged(&["-O2", flag]) {
                Judged::Refused(why) => assert!(why.starts_with(&format!("{flag} in the C flags: ")), "{why}"),
                given => panic!("{flag}: {given:?}"),
            }
        }
    }

    /// Choice 2605: a word of a printed command comes back from the shell as it was.
    #[test]
    fn a_printed_word_is_quoted_unless_plain() {
        assert_eq!(shell_word("libcalc.a"), "libcalc.a");
        assert_eq!(shell_word("-L/usr/lib"), "-L/usr/lib");
        assert_eq!(shell_word(""), "''");
        assert_eq!(shell_word("lib$(x) y.a"), "'lib$(x) y.a'");
        let quote = if cfg!(windows) { "'it''s'" } else { r"'it'\''s'" };
        assert_eq!(shell_word("it's"), quote);
    }

    /// Choice 2605: a link at the name is replaced by the file, and what it points at is left as it was.
    #[cfg(unix)]
    #[test]
    fn a_file_written_new_replaces_a_link() {
        let dir = std::env::temp_dir().join(format!("sg-write-new-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("kept"), "kept").unwrap();
        for target in ["kept", "none"] {
            let at = dir.join(format!("at-{target}"));
            std::os::unix::fs::symlink(dir.join(target), &at).unwrap();
            super::write_new(&at, b"new").unwrap();
            assert!(!std::fs::symlink_metadata(&at).unwrap().file_type().is_symlink());
            assert_eq!(std::fs::read(&at).unwrap(), b"new");
        }
        assert_eq!(std::fs::read(dir.join("kept")).unwrap(), b"kept");
        assert!(!dir.join("none").exists());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 3);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
