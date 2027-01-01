//! The C compiler a program is built with, and what it is given on each system besides the C:
//! on Linux and macOS the one `CC` names, else the system's `cc`, with C's math library and threads; on Windows Clang with
//! LLVM's linker, C's library linked into the program (`/MT`), a stack of 8 MB for the main thread
//! and a manifest (see `MANIFEST`). The back end's tests build with the same.

use std::path::Path;

/// Where LLVM's installer puts Clang on Windows.
#[cfg(windows)]
const LLVM_CLANG: &str = r"C:\Program Files\LLVM\bin\clang.exe";

/// What gives a machine a C compiler. On Windows [`compiler`] says it, which looks for one.
pub const INSTALL: &str = match () {
    () if cfg!(target_os = "macos") => "`xcode-select --install` installs one",
    () if cfg!(windows) => "install LLVM (`winget install LLVM.LLVM`)",
    () => "`apt install gcc libc6-dev`, `dnf install gcc`, `apk add gcc musl-dev` or `pacman -S gcc` installs one",
};

/// The C compiler: the one `CC` names, as C's builds have it (1533); else `cc` on Linux and macOS,
/// and on Windows `clang` on the `PATH`, else the one LLVM's installer puts in its folder; none of
/// them is an error that says what to install.
pub fn compiler() -> Result<String, String> {
    if let Some(cc) = std::env::var("CC").ok().filter(|cc| !cc.is_empty()) {
        return Ok(cc);
    }
    #[cfg(windows)]
    {
        if identity("clang".as_ref()).is_ok_and(|said| said.contains("clang version")) {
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

/// The C compiler of a program; of a static one on Linux, which holds its C library itself, one that links musl (choices 1928 and
/// 1929), whose licence asks for no more than its own words beside the program. The licence of glibc, the LGPL, asks that whoever has
/// the program can link it with another glibc. It is the one `CC` names; where the system's own C library is musl, as on Alpine, its
/// `cc`; else `musl-gcc` on the `PATH`. sg carries no musl.
pub fn compiler_of(static_program: bool) -> Result<String, String> {
    if !static_program || !cfg!(target_os = "linux") {
        return compiler();
    }
    let install = "`apt install musl-tools`, `dnf install musl-gcc` or `pacman -S musl` gives `musl-gcc`; on Alpine the system's `cc` links musl";
    if let Some(cc) = std::env::var("CC").ok().filter(|cc| !cc.is_empty()) {
        return match links_glibc(&cc) {
            true => Err(format!("--static: `CC` names `{cc}`, which links glibc, and a static program holds musl\n  hint: without `CC`, sg takes `musl-gcc`: {install}")),
            false => Ok(cc),
        };
    }
    let own = asked("cc".as_ref(), &["-dumpmachine".into()]);
    if own.is_ok_and(|(machine, _)| machine.trim_end().contains("-musl")) {
        return Ok("cc".to_string());
    }
    let there = std::env::var_os("PATH").is_some_and(|path| std::env::split_paths(&path).any(|folder| folder.join("musl-gcc").is_file()));
    match there {
        true => Ok("musl-gcc".to_string()),
        false => Err(format!("--static: there is no C compiler that links musl, which a static program holds in place of the system's C library\n  hint: {install}")),
    }
}

/// Whether a C compiler links glibc, whose headers say so.
fn links_glibc(compiler: &str) -> bool {
    let names = ["-dM", "-E", "-include", "features.h", "-x", "c", "/dev/null"].map(std::ffi::OsString::from);
    asked(compiler.as_ref(), &names).is_ok_and(|(names, _)| names.contains("#define __GLIBC__ "))
}

/// What the C compiler is given besides for a static program on Linux: code that may be placed anywhere, so that each run finds it at
/// another address as that of any other program, no loader, and the table in which a panic that is unwound finds the frames, which
/// `musl-gcc` does not ask the linker for. On Windows every program holds its C library.
pub fn static_flags(static_program: bool) -> Vec<String> {
    match static_program && cfg!(target_os = "linux") {
        true => ["-fPIE", "-static-pie", "-Wl,--eh-frame-hdr"].map(String::from).to_vec(),
        false => Vec::new(),
    }
}

/// Whether a program of Linux asks for a loader: it is then one that needs libraries where it runs.
pub fn asks_for_a_loader(program: &Path) -> bool {
    let Ok(bytes) = std::fs::read(program) else { return false };
    let number = |at: usize, long: usize| bytes.get(at..at + long).map_or(0, |found| found.iter().rev().fold(0u64, |sum, byte| sum << 8 | u64::from(*byte)));
    // The table of the segments of a file of 64 bits: where it starts, how long an entry is and how many there are.
    let (start, long, many) = (number(32, 8) as usize, number(54, 2) as usize, number(56, 2) as usize);
    const INTERP: u64 = 3;
    bytes.starts_with(b"\x7fELF") && (0..many).any(|entry| number(start.saturating_add(entry * long), 4) == INTERP)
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
            "-static" | "-static-pie" => Some("a program that holds its C library itself is built with --static"),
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

/// What a release build compiled by GCC is given right after its level. GCC adds up the items of
/// a loop in one sum, two of them in a round where it writes the loop for the registers of SIMD,
/// and Clang in two sums, four in a round. A loop of the program that only adds to sums is marked
/// (`SG_SUM_LOOP`) and GCC writes it four times over; with these each copy has a sum of its
/// own. They change nothing in a loop that is not marked. Only a compiler that says it is GCC is
/// given them, since Clang does not know them; the C files of `std` are compiled without them
/// (`slowed`).
pub fn release_flags(compiler: &str) -> Vec<String> {
    if is_clang(compiler) {
        return Vec::new();
    }
    match identity(std::ffi::OsStr::new(compiler)) {
        Ok(said) if said.contains("Free Software Foundation") => GCC_RELEASE.iter().map(|flag| (*flag).to_string()).collect(),
        _ => Vec::new(),
    }
}

/// See `release_flags`.
const GCC_RELEASE: &[&str] = &["-fvariable-expansion-in-unroller", "--param", "max-variable-expansions-in-unroller=3"];

/// The C compiler as a message names it, when it is not known which one was found.
pub fn shown_here() -> String {
    shown_of(false)
}

/// See `shown_here`; that of a static program.
pub fn shown_of(static_program: bool) -> String {
    compiler_of(static_program).map_or_else(|_| if cfg!(windows) { "clang".to_string() } else { "cc".to_string() }, |compiler| shown(&compiler))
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
/// user, and at a name no one could guess (choice 1333). Removed when the build is done; that of a
/// build which was stopped before, by the first that comes after (choice 4613).
pub struct Work(std::path::PathBuf);

impl Work {
    pub fn new() -> std::io::Result<Self> {
        static LOOKED: std::sync::Once = std::sync::Once::new();
        LOOKED.call_once(|| crate::sys::remove_old_folders(&std::env::temp_dir()));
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

/// Has the linker leave out what nothing calls of what stands in a section of its own.
pub(crate) const LEAVES_OUT: &str = if cfg!(target_os = "macos") { "-Wl,-dead_strip" } else { "-Wl,--gc-sections" };

/// What makes a static library of objects: `ar` on Linux and macOS; on Windows LLVM's
/// `llvm-lib`, from the folder of the C compiler when it is named with one, else from `PATH`.
pub fn archive(out: &Path, objects: &[impl AsRef<std::ffi::OsStr>]) -> std::process::Command {
    if !cfg!(windows) {
        let mut ar = std::process::Command::new("ar");
        ar.arg("rcs").arg(out).args(objects);
        return ar;
    }
    let lib = compiler()
        .ok()
        .and_then(|cc| Path::new(&cc).parent().filter(|dir| !dir.as_os_str().is_empty()).map(|dir| dir.join("llvm-lib.exe")))
        .filter(|lib| lib.exists())
        .map_or_else(|| "llvm-lib".into(), |lib| lib.into_os_string());
    let mut made = std::process::Command::new(lib);
    made.arg("/nologo").arg(format!("/out:{}", out.display())).args(objects);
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

/// How far the C compiler optimises a release build: as far as Rust's does, `-O3` (choice 4066).
pub const RELEASE: &str = "-O3";
/// How far it optimises the C files of `std`, whatever the program around them: those of HACL\*
/// and fiat-crypto keep the time of a secret, and less is done here to C that says so (4066).
const RELEASE_STD_C: &str = "-O2";

/// The arguments of a release build as the C files of `std` are compiled with them: their level in
/// place of sg's own, and without what sg gives GCC right after its level (`release_flags`). A
/// level or a flag the user gave after `--` comes later and stays, so it is the one that counts.
fn slowed<'a>(args: impl Iterator<Item = &'a std::ffi::OsStr>) -> Vec<std::ffi::OsString> {
    let args: Vec<&std::ffi::OsStr> = args.collect();
    let Some(own) = args.iter().position(|arg| *arg == RELEASE) else {
        return args.into_iter().map(std::ffi::OsStr::to_owned).collect();
    };
    let after = &args[own + 1..];
    let besides = if after.len() >= GCC_RELEASE.len() && after.iter().zip(GCC_RELEASE).all(|(arg, flag)| **arg == **flag) { GCC_RELEASE.len() } else { 0 };
    let level = std::ffi::OsStr::new(RELEASE_STD_C);
    args[..own].iter().copied().chain(std::iter::once(level)).chain(after[besides..].iter().copied()).map(std::ffi::OsStr::to_owned).collect()
}

/// How long an object of the C of `std` is kept in the cache after it was last used.
const APART_KEPT: std::time::Duration = std::time::Duration::from_secs(30 * 24 * 60 * 60);

/// A file that what is linked needs and that is made while the units of the program are compiled (choice 4561).
pub struct Ahead(Option<std::thread::JoinHandle<Result<std::path::PathBuf, String>>>);

impl Ahead {
    fn new(make: impl FnOnce() -> Result<std::path::PathBuf, String> + Send + 'static) -> Ahead {
        Ahead(Some(std::thread::spawn(make)))
    }

    /// The file, when it is there.
    pub fn file(mut self) -> Result<std::path::PathBuf, String> {
        self.0.take().expect("asked once").join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    }
}

/// One nobody asks for any more has ended before another writes the same files.
impl Drop for Ahead {
    fn drop(&mut self) {
        if let Some(made) = self.0.take() {
            let _ = made.join();
        }
    }
}

/// What of a program is compiled.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum What {
    Unit,
    StdC,
    Allocator,
}

/// The calls of the C compiler that run beside each other in this process: no more than there are processors.
struct Beside {
    now: usize,
    /// So many wait that are not of the allocator.
    waiting: usize,
    /// A unit was compiled, or none has to be: until then a processor is left free for the first.
    units: bool,
}
static BESIDE: std::sync::Mutex<Beside> = std::sync::Mutex::new(Beside { now: 0, waiting: 0, units: false });
static CHANGED: std::sync::Condvar = std::sync::Condvar::new();

fn beside() -> std::sync::MutexGuard<'static, Beside> {
    BESIDE.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Runs `command`, which compiles `what`, when a processor is free for it. A program waits longest for its largest units, so the
/// parts of the allocator, which are short, come after them.
pub(crate) fn compiled(command: &mut std::process::Command, what: What) -> std::io::Result<std::process::Output> {
    let processors = std::thread::available_parallelism().map_or(1, |n| n.get());
    let last = what == What::Allocator;
    let mut running = beside();
    running.waiting += usize::from(!last);
    while match last {
        true => running.waiting > 0 || running.now >= (processors - usize::from(!running.units)).max(1),
        false => running.now >= processors,
    } {
        running = CHANGED.wait(running).unwrap_or_else(|poisoned| poisoned.into_inner());
    }
    running.waiting -= usize::from(!last);
    running.units |= what == What::Unit;
    running.now += 1;
    drop(running);
    CHANGED.notify_all();
    let ran = command.stdin(std::process::Stdio::null()).output();
    beside().now -= 1;
    CHANGED.notify_all();
    ran
}

/// Tells that no unit is left to be compiled.
pub(crate) fn units_done() {
    beside().units = true;
    CHANGED.notify_all();
}

/// The C files of `std` that the C `code` of a program carries (those of HACL\* and fiat-crypto),
/// compiled apart (choice 3519): `cc`, the whole command that builds the program, is given
/// `-DSG_STD_C_APART`, and what it links besides is an object of them, which the cache keeps for the compiler, its flags
/// and the text, so that the next program built with the same flags does not compile them
/// again. None when the program carries none. Without a cache it is made in `work`.
pub fn apart(cc: &mut std::process::Command, code: &str, work: &Path) -> Option<Ahead> {
    use crate::emit_c::{STD_C_BEGIN, STD_C_END};
    let (text, _) = code.split_once(STD_C_BEGIN)?.1.split_once(STD_C_END)?;
    let (compiler, work) = (cc.get_program().to_owned(), work.to_owned());
    let flags = compile_only(slowed(cc.get_args()).iter().map(|arg| arg.as_os_str()));
    // A check of theirs that fails says which file it stands in (`__FILE__`): in a program that goes to others that is no folder of
    // whoever built it. A debugger asks for the file where it lies.
    let named = if is_debugged(flags.iter().map(|flag| flag.to_string_lossy())) { "" } else { "#line 1 \"std.c\"\n" };
    let source = format!("{named}#if defined(__linux__) && !defined(_GNU_SOURCE)\n#define _GNU_SOURCE\n#endif\n{text}");
    cc.arg("-DSG_STD_C_APART");
    Some(Ahead::new(move || {
        let mut sum = made_with(&compiler, &flags)?;
        sum.update(source.as_bytes());
        let key = crate::sha256::hex(&sum.finish()[..16]);
        kept(&key, "o", &source, &work, |c_file, made| {
            match compiled(std::process::Command::new(&compiler).args(&flags).arg("-c").arg("-o").arg(made).arg(c_file), What::StdC) {
                Ok(output) if output.status.success() => Ok(()),
                Ok(output) => Err(format!("the C files of `std` could not be compiled apart: {}", first_lines(&output.stderr))),
                Err(error) => Err(format!("the C compiler could not be run: {error}")),
            }
        })
    }))
}

/// Whether a build with those flags of the C compiler is one for a debugger.
pub(crate) fn is_debugged(mut flags: impl Iterator<Item = impl AsRef<str>>) -> bool {
    flags.any(|flag| flag.as_ref().starts_with("-g") && flag.as_ref() != "-g0" && !flag.as_ref().starts_with("-gno"))
}

/// Keeps the names SG gives to the `object` of a static library, which the C compiler `compiler` made, in that library: those its units
/// have from each other (`sg.`) and those of the C files of `std` (`sg_`, as no `export` function may be named), so that a
/// program may link two libraries of SG. A function of a C file of the library stays seen (choice 862).
///
/// So does what the compiler itself hides (`DW.ref.__gcc_personality_v0`): every object has it, and the linker takes that of the
/// first. Were it this one's alone, a panic would not unwind through the second library of SG in a program.
pub fn hide(compiler: &std::ffi::OsStr, object: &Path) -> Result<(), String> {
    use std::process::Command;
    if cfg!(windows) {
        let at = |error: std::io::Error| format!("{}: {error}", object.display());
        let mut bytes = std::fs::read(object).map_err(at)?;
        hide_in_coff(&mut bytes)?;
        return std::fs::write(object, bytes).map_err(at);
    }
    if !cfg!(target_os = "macos") {
        let named = done(Command::new(compiler).arg("-print-prog-name=objcopy"))?;
        // The sanitizer of addresses gives each variable that is seen a name more.
        let names = ["--localize-symbol=sg[._]*", "--localize-symbol=__odr_asan*sg[._]*"];
        return done(Command::new(String::from_utf8_lossy(&named.stdout).trim()).arg("--wildcard").args(names).arg(object)).map(drop);
    }
    let said = done(Command::new("nm").arg("-gUj").arg(object))?;
    let names: String = String::from_utf8_lossy(&said.stdout).lines().filter(|name| name.starts_with("_sg_")).map(|name| format!("{name}\n")).collect();
    if names.is_empty() {
        return Ok(());
    }
    let listed = object.with_extension("names");
    std::fs::write(&listed, names).map_err(|error| format!("cannot write {}: {error}", listed.display()))?;
    done(Command::new("nmedit").arg("-R").arg(&listed).arg(object)).map(drop)
}

/// `hide` in an object of Windows, which LLVM's `objcopy` does not do: what it shows is a record of its table of names, and one that
/// it has itself and that starts with `sg_` is made `static` there.
fn hide_in_coff(object: &mut [u8]) -> Result<(), String> {
    const RECORD: usize = 18;
    const EXTERNAL: u8 = 2;
    const STATIC: u8 = 3;
    let number = |object: &[u8], at: usize, bytes: usize| object[at..at + bytes].iter().rev().fold(0, |number, byte| number << 8 | usize::from(*byte));
    // Which processor it is for, x86-64 or ARM64, is what such an object begins with.
    if object.len() < 20 || ![0x8664, 0xaa64].contains(&number(object, 0, 2)) {
        return Err("the C compiler wrote no object of Windows".to_string());
    }
    let (table, records) = (number(object, 8, 4), number(object, 12, 4));
    let mut at = 0;
    while at < records {
        let record = table + at * RECORD;
        // A name longer than 8 letters stands after the table.
        let name = if number(object, record, 4) == 0 { table + records * RECORD + number(object, record + 4, 4) } else { record };
        let section = number(object, record + 12, 2);
        if object[record + 16] == EXTERNAL && section != 0 && object[name..].starts_with(b"sg_") {
            object[record + 16] = STATIC;
        }
        // Records that say more of the name come after it.
        at += 1 + usize::from(object[record + 17]);
    }
    Ok(())
}

/// Runs a command to its end: what it came to, or why it failed.
pub(crate) fn done(command: &mut std::process::Command) -> Result<std::process::Output, String> {
    let name = command.get_program().to_string_lossy().into_owned();
    match command.stdin(std::process::Stdio::null()).output() {
        Ok(output) if output.status.success() => Ok(output),
        Ok(output) => Err(format!("{name}: {}", first_lines(&output.stderr))),
        Err(error) => Err(format!("{name} could not be run: {error}")),
    }
}

/// The start of what a C compiler wrote.
pub fn first_lines(said: &[u8]) -> String {
    String::from_utf8_lossy(said).lines().take(12).collect::<Vec<_>>().join("\n")
}

/// The folder `name` of the cache, made if it is not there. An object others could write would be
/// code of theirs in the program: the folder is the user's alone, as the cache of packages is
/// (choice 2648).
pub(crate) fn kept_folder(name: &str) -> Result<std::path::PathBuf, String> {
    let folder = crate::fetch::made_cache()?.join(name);
    crate::sys::make_own(&folder).map_err(|error| format!("cannot make {}: {error}", folder.display()))?;
    match crate::sys::not_own(&folder) {
        Some(why) => Err(format!("the folder {} {why}", folder.display())),
        None => Ok(folder),
    }
}

/// Whether a file can be made in a folder of the cache, which may lie on a disk that is only read.
pub(crate) fn can_be_written(folder: &Path) -> bool {
    let probe = folder.join(unlike("probe"));
    let made = std::fs::File::create_new(&probe).is_ok();
    let _ = std::fs::remove_file(&probe);
    made
}

/// A name for what is on its way into the cache that nothing else has: the processes of two containers that share a cache may
/// have the same number.
pub(crate) fn unlike(key: &str) -> String {
    use std::hash::{BuildHasher, Hasher};
    format!(".{key}.{:016x}", std::hash::RandomState::new().build_hasher().finish())
}

/// What is known of an object of the cache that is there. One with nothing in it, which a machine that lost its power leaves of a
/// file written shortly before, is taken away.
pub(crate) fn is_there(object: &Path) -> Option<std::fs::Metadata> {
    let known = std::fs::metadata(object).ok().filter(|known| known.is_file())?;
    if known.len() == 0 {
        let _ = std::fs::remove_file(object);
        return None;
    }
    Some(known)
}

/// Takes files away of which no program could be linked: the next build makes those of the cache again.
pub fn forget(files: &[std::path::PathBuf]) {
    NOT_READY.store(true, std::sync::atomic::Ordering::Relaxed);
    for file in files {
        let _ = std::fs::remove_file(file);
    }
}

/// The file `key` of the cache, which `make` makes under another name from the C file `source` is
/// written to, unless it is there already. Where there is no cache that can be written, it is made in `work`, for one build.
fn kept(key: &str, extension: &str, source: &str, work: &Path, make: impl FnOnce(&Path, &Path) -> Result<(), String>) -> Result<std::path::PathBuf, String> {
    // The C beside the object, where a debugger finds the lines it names. Its time is when the
    // object was last used, which `prune` reads: the object itself is left as it was made, since
    // on macOS the linker writes its time into the map of the program's debugging information,
    // and `dsymutil` leaves out an object whose time has moved since, with a warning, as another
    // build that used it at the same time would move it.
    let named = |folder: &Path| (folder.join(format!("{key}.{extension}")), folder.join(format!("{key}.c")));
    let written = |c_file: &Path| write_new(c_file, source.as_bytes()).map_err(|error| format!("cannot write {}: {error}", c_file.display()));
    // One build at a time makes the object of a key in this process; the tests build many
    // programs at once.
    let busy = {
        static BUSY: std::sync::Mutex<std::collections::BTreeMap<String, std::sync::Arc<std::sync::Mutex<()>>>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
        BUSY.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).entry(key.to_string()).or_default().clone()
    };
    let _held = busy.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let folder = kept_folder("c").ok();
    if let Some((object, c_file)) = folder.as_deref().map(named).filter(|(object, c_file)| is_there(object).is_some() && c_file.is_file()) {
        let _ = std::fs::File::options().write(true).open(c_file).and_then(|file| file.set_modified(std::time::SystemTime::now()));
        return Ok(object);
    }
    let Some(folder) = folder.filter(|folder| can_be_written(folder)) else {
        let (object, c_file) = named(work);
        written(&c_file)?;
        return make(&c_file, &object).map(|()| object);
    };
    let (object, c_file) = named(&folder);
    written(&c_file)?;
    let made = folder.join(format!("{}.{extension}", unlike(key)));
    let built = make(&c_file, &made).and_then(|()| place(&made, &object));
    if built.is_err() {
        let _ = std::fs::remove_file(&made);
    }
    built?;
    prune(&folder);
    Ok(object)
}

/// A program could not be linked with what the cache had: the allocator is compiled from now on, since the one `sg` brings may be why.
static NOT_READY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The allocator `sg` carries (`src/mimalloc.rs`, choices 4067 and 4077), for `cc`, the whole command that
/// builds a program, which is given `-DSG_MIMALLOC`: a library, which the cache keeps for the compiler, its
/// flags and the files, as it keeps the C of `std`. Without a cache it is made in `work`. Most often `sg` brings it ready, and it is
/// only written out (choice 4620).
pub fn allocator(cc: &mut std::process::Command, work: &Path) -> Ahead {
    use crate::mimalloc::{FILES, READY};
    let (compiler, flags, work) = (cc.get_program().to_owned(), allocator_flags(cc.get_args()), work.to_owned());
    cc.arg("-DSG_MIMALLOC");
    Ahead::new(move || {
        let parts = crate::mimalloc::parts();
        let mut sum = made_with(&compiler, &flags)?;
        let own = flags.iter().all(|flag| crate::allocator::OWN.iter().any(|own| flag == own));
        let brought = READY.iter().filter(|_| own).flat_map(|ready| [ready.place, ready.sum]);
        for word in crate::allocator::made_of(FILES, &parts).chain(brought) {
            sum.update(word.as_bytes());
            sum.update(&[0]);
        }
        let key = crate::sha256::hex(&sum.finish()[..16]);
        let extension = if cfg!(windows) { "o" } else { "a" };
        kept(&key, extension, "/* mimalloc, compiled for the programs of sg */\n", &work, |_, made| {
            if let Some(library) = if own { ready_for(&compiler, &flags) } else { None } {
                return std::fs::write(made, library).map_err(|error| format!("cannot write {}: {error}", made.display()));
            }
            crate::allocator::make(&compiler, &flags, FILES, &parts, &work.join("mimalloc"), made, |command| {
                let ran = compiled(command, What::Allocator);
                ended_well(command, ran)
            })
        })
    })
}

/// The allocator `sg` brings for a program that `compiler` makes with `flags`, all of which are of `allocator::OWN`: one for the same
/// place. A compiler that is given flags nobody sees here, by the script it is, by a file of its own or by a variable, makes its own.
fn ready_for(compiler: &std::ffi::OsStr, flags: &[std::ffi::OsString]) -> Option<&'static [u8]> {
    let unseen = script(compiler).is_some_and(|text| text.starts_with(b"#!")) || std::env::var_os("CCC_OVERRIDE_OPTIONS").is_some() || identity(compiler).ok()?.contains("Configuration file: ");
    if unseen || crate::mimalloc::READY.is_empty() || NOT_READY.load(std::sync::atomic::Ordering::Relaxed) {
        return None;
    }
    let asks: Vec<std::ffi::OsString> = flags.iter().cloned().chain(crate::allocator::NAMES.iter().map(Into::into)).collect();
    let place = crate::allocator::place(&asked(compiler, &asks).ok()?.0)?;
    crate::mimalloc::READY.iter().find(|ready| ready.place == place).map(|ready| ready.library)
}

/// Whether `command` did what it was run for, else what it said.
fn ended_well(command: &std::process::Command, ran: std::io::Result<std::process::Output>) -> Result<(), String> {
    match ran {
        Ok(output) if output.status.success() => Ok(()),
        Ok(output) => Err(first_lines(&output.stderr)),
        Err(error) => Err(format!("{} could not be run: {error}", command.get_program().to_string_lossy())),
    }
}

/// Has `cc` link the `library` of the allocator. The linker takes it in only where the
/// program calls it, so one that takes no memory for its values is as small as it was.
pub fn with_allocator(cc: &mut std::process::Command, library: &Path) {
    match cfg!(windows) {
        // An object between these two is taken in as one of a library is.
        true => cc.arg("-Wl,/start-lib").arg(library).args(["-Wl,/end-lib", "-lpsapi", "-luser32", "-ladvapi32", "-lbcrypt"]),
        // What nothing calls is left out, which halves what the library adds.
        false => cc.arg(library).arg(LEAVES_OUT),
    };
}

/// The flags of a command that builds a program that the allocator is compiled with too: those that
/// say for which machine and how far to optimise. What names a header, a folder of them or a
/// macro is the program's, and could reach the files of another mimalloc, and so could what is
/// handed on to a part of the compiler (`-Xclang -include`). No panic goes through the allocator, so it is the same for a program
/// that unwinds one (`unwind_flags`).
fn allocator_flags<'a>(args: impl Iterator<Item = &'a std::ffi::OsStr>) -> Vec<std::ffi::OsString> {
    const PROGRAM: &[&str] = &["-D", "-U", "-I", "-F", "-include", "-imacros", "-isystem", "-iquote", "-idirafter", "-iframework", "-iprefix", "-iwithprefix", "-Xclang", "-Xpreprocessor", "-g", "-W", "-fexceptions", "-fasync-exceptions"];
    let mut flags = Vec::new();
    let mut words = compile_only(slowed(args).iter().map(|arg| arg.as_os_str())).into_iter();
    while let Some(flag) = words.next() {
        let text = flag.to_string_lossy();
        // A value goes with its flag, whatever it looks like (`-Xclang -Wno-x`).
        let value = if WITH_VALUE.contains(&&*text) { words.next() } else { None };
        if !PROGRAM.iter().any(|start| text.starts_with(start)) {
            flags.push(flag);
            flags.extend(value);
        }
    }
    flags
}

/// The flags of a C compiler whose value may be the word after them. One that is not here loses
/// its value where a file is compiled alone, and takes the flag after it for one.
const WITH_VALUE: &[&str] = &[
    "-D", "-U", "-I", "-F", "-B", "-include", "-imacros", "-isystem", "-iquote", "-idirafter", "-iframework", "-iprefix", "-iwithprefix", "-iwithprefixbefore", "-isysroot", "--sysroot", "--param",
    "-arch", "-target", "-Xclang", "-Xpreprocessor", "-Xassembler", "-mllvm",
];

/// The flags of a release build as a unit of the program (`units.rs`) is compiled with them, in the place of its level (choice 4561);
/// what the user gave after `--` comes later and counts. A unit is `calm` where nothing in it goes round a loop or is called by
/// one: there GCC's lowest level, with what makes code smaller besides, takes half the time and gives code as quick. Clang takes
/// as long at any level, and gets its flags as they are.
pub(crate) fn unit_flags(compiler: &std::ffi::OsStr, flags: &[std::ffi::OsString], calm: bool) -> Vec<std::ffi::OsString> {
    let own = flags.iter().position(|flag| *flag == RELEASE).filter(|_| calm && identity(compiler).is_ok_and(|said| said.contains("Free Software Foundation")));
    let Some(own) = own else { return flags.to_vec() };
    flags[..own].iter().cloned().chain(GCC_CALM.iter().map(std::ffi::OsString::from)).chain(flags[own + 1..].iter().cloned()).collect()
}

/// See `unit_flags`. GCC lets the functions it writes into their callers make a program larger by two fifths at most, but a text of
/// less than 10,000 instructions as large as it likes: units are smaller than that, and the program they make is not. Where a loop
/// is, that is as it should be: held to the same limit, a loop over dates took three times as long.
const GCC_CALM: &[&str] = &[
    "-O1", "--param=large-unit-insns=1000", "-finline-functions", "-finline-small-functions", "-findirect-inlining", "-fpartial-inlining", "-ftree-vrp", "-fcrossjumping", "-foptimize-sibling-calls",
    "-fstore-merging", "-fcode-hoisting",
];

/// `cc`, which builds the C `code` of a program with the C files of `std` in it, where they are
/// not compiled apart: at the level those keep, if it carries any.
pub fn together(cc: std::process::Command, code: &str) -> std::process::Command {
    if !code.contains(crate::emit_c::STD_C_BEGIN) {
        return cc;
    }
    let mut slow = std::process::Command::new(cc.get_program());
    slow.args(slowed(cc.get_args()));
    slow
}

/// The flags of the linker whose value is the word after them, and those with more words than one.
const LINKERS: &[&str] = &[
    "-o", "-Xlinker", "-l", "-L", "-z", "-u", "-T", "-e", "--entry", "-framework", "-rpath", "-install_name", "-undefined", "-weak_framework", "-weak_library", "-lazy_framework", "-lazy_library",
    "-needed_framework", "-needed_library", "-reexport_framework", "-reexport_library", "-force_load", "-current_version", "-compatibility_version", "-exported_symbols_list",
    "-unexported_symbols_list", "-bundle_loader", "-dylib_file", "-dylinker_install_name", "-filelist", "-image_base", "-init", "-multiply_defined", "-pagezero_size", "-read_only_relocs", "-seg1addr",
    "-seg_addr_table", "-sub_library", "-sub_umbrella", "-umbrella", "-allowable_client", "-client_name", "-weak_reference_mismatches",
];
const LINKERS_MANY: &[(&str, usize)] = &[("-sectcreate", 3), ("-sectalign", 3), ("-sectorder", 3), ("-segprot", 3), ("-segcreate", 3), ("-segaddr", 2), ("-sectobjectsymbols", 2)];

/// The flags of a command that builds a program that also compile a file alone: none that
/// names the output, a file or what is only the linker's, which the C compiler would say it did
/// not use.
pub fn compile_only<'a>(args: impl Iterator<Item = &'a std::ffi::OsStr>) -> Vec<std::ffi::OsString> {
    parted(args).0
}

/// Whether a command that builds a program has a word that is neither a flag nor the value of one known here nor a file: the value
/// of a flag nothing is known of, which only the whole command can be given.
pub(crate) fn has_unknown_word<'a>(args: impl Iterator<Item = &'a std::ffi::OsStr>) -> bool {
    parted(args).1.iter().any(|word| !Path::new(word).exists())
}

/// The flags of a command that compile, and its words that are no flag.
fn parted<'a>(args: impl Iterator<Item = &'a std::ffi::OsStr>) -> (Vec<std::ffi::OsString>, Vec<std::ffi::OsString>) {
    let (mut flags, mut files) = (Vec::new(), Vec::new());
    let mut args = args.peekable();
    while let Some(arg) = args.next() {
        let text = arg.to_string_lossy();
        match &*text {
            "-c" | "-shared" | "-static" | "-static-pie" => {}
            word if LINKERS.contains(&word) => _ = args.next(),
            word if LINKERS_MANY.iter().any(|(flag, _)| *flag == word) => {
                let values = LINKERS_MANY.iter().find(|(flag, _)| *flag == word).map_or(0, |(_, values)| *values);
                args.by_ref().take(values).for_each(drop);
            }
            _ if !text.starts_with('-') => files.push(arg.to_owned()),
            _ if ["-l", "-L", "-Wl,", "-fuse-ld="].iter().any(|start| text.starts_with(start)) => {}
            word if WITH_VALUE.contains(&word) => {
                flags.push(arg.to_owned());
                flags.extend(args.next().map(|value| value.to_owned()));
            }
            _ => flags.push(arg.to_owned()),
        }
    }
    (flags, files)
}

/// What the C compiler says it is (`--version`).
pub(crate) fn identity(compiler: &std::ffi::OsStr) -> Result<String, String> {
    asked(compiler, &["--version".into()]).map(|(said, _)| said)
}

/// What the C compiler writes to its output and to its error when it is run with `args`, asked once in a process.
fn asked(compiler: &std::ffi::OsStr, args: &[std::ffi::OsString]) -> Result<(String, String), String> {
    type Said = std::collections::BTreeMap<Vec<std::ffi::OsString>, (String, String)>;
    static KNOWN: std::sync::Mutex<Said> = std::sync::Mutex::new(Said::new());
    let mut known = KNOWN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let words: Vec<std::ffi::OsString> = std::iter::once(compiler.to_owned()).chain(args.iter().cloned()).collect();
    if let Some(said) = known.get(&words) {
        return Ok(said.clone());
    }
    let output = std::process::Command::new(compiler).args(args).stdin(std::process::Stdio::null()).output().map_err(|error| format!("the C compiler could not be run: {error}"))?;
    let said = (String::from_utf8_lossy(&output.stdout).into_owned(), String::from_utf8_lossy(&output.stderr).into_owned());
    known.insert(words, said.clone());
    Ok(said)
}

/// The file `name` (`libz.so`) where the C compiler looks for what it links, if it is there.
pub(crate) fn linked_from(compiler: &std::ffi::OsStr, name: &str) -> Option<std::path::PathBuf> {
    let (said, _) = asked(compiler, &[format!("-print-file-name={name}").into()]).ok()?;
    Some(std::path::PathBuf::from(said.trim_end())).filter(|path| path.is_absolute() && path.is_file())
}

/// The start of the sum an object of the cache is named by, before its text: the compiler, what it says it is, its flags, and what
/// these leave to the machine, to files or to the environment, since a cache may be taken from one machine to another.
pub(crate) fn made_with(compiler: &std::ffi::OsStr, flags: &[std::ffi::OsString]) -> Result<crate::sha256::Sha256, String> {
    let mut sum = crate::sha256::Sha256::default();
    let mut add = |part: &[u8]| {
        sum.update(part);
        sum.update(&[0]);
    };
    add(compiler.as_encoded_bytes());
    flags.iter().for_each(|flag| add(flag.as_encoded_bytes()));
    let said = identity(compiler)?;
    add(said.as_bytes());
    // GCC does not tell there which machine it compiles for.
    if !said.contains("Target: ") {
        add(asked(compiler, &["-dumpmachine".into()])?.0.as_bytes());
    }
    // `-march=native`: the commands the compiler would run name the processor it found.
    if flags.iter().any(|flag| flag.to_string_lossy().ends_with("=native")) {
        let asks: Vec<std::ffi::OsString> = flags.iter().cloned().chain(["-###", "-E", "-x", "c", "-"].map(Into::into)).collect();
        add(asked(compiler, &asks)?.1.as_bytes());
    }
    // What it reads besides: the script it may be, the file of flags Clang says it has, and what the flags name.
    script(compiler).iter().for_each(|text| add(text));
    let own = said.lines().filter_map(|line| line.strip_prefix("Configuration file: ")).map(std::path::PathBuf::from);
    own.chain(flags.iter().map(|flag| Path::new(flag.to_string_lossy().split_once('=').map_or(&*flag.to_string_lossy(), |(_, value)| value)).to_owned())).filter_map(|path| held(&path)).for_each(|text| add(&text));
    let folders = flags.iter().zip(flags.iter().skip(1)).filter(|(flag, _)| *flag == "-B").map(|(_, folder)| folder.to_string_lossy().into_owned());
    for folder in folders.chain(flags.iter().filter_map(|flag| flag.to_string_lossy().strip_prefix("-B").map(str::to_owned))).filter(|folder| !folder.is_empty()) {
        let mut files: Vec<String> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|entry| format!("{:?} {:?}", entry.file_name(), std::fs::metadata(entry.path()).map(|known| (known.len(), known.modified().ok())).ok())).collect();
        files.sort();
        files.iter().for_each(|file| add(file.as_bytes()));
    }
    let variables = ["CCC_OVERRIDE_OPTIONS", "GCC_EXEC_PREFIX", "COMPILER_PATH"].into_iter().chain(["MACOSX_DEPLOYMENT_TARGET", "SDKROOT"].into_iter().filter(|_| cfg!(target_os = "macos")));
    variables.for_each(|name| add(std::env::var_os(name).unwrap_or_default().as_encoded_bytes()));
    Ok(sum)
}

/// What a file holds; of a large one, how long it is and when it was written.
fn held(path: &Path) -> Option<Vec<u8>> {
    let known = std::fs::metadata(path).ok().filter(|known| known.is_file())?;
    match known.len() {
        ..=65_536 => std::fs::read(path).ok(),
        long => Some(format!("{long} {:?}", known.modified().ok()).into_bytes()),
    }
}

/// The text of a script that stands for a C compiler (`CC=./cc.sh`, `musl-gcc`), which may give it flags of its own and still say
/// it is the same: a file as small as no compiler is.
fn script(compiler: &std::ffi::OsStr) -> Option<Vec<u8>> {
    let name = Path::new(compiler);
    let at = match name.components().count() {
        1 => std::env::split_paths(&std::env::var_os("PATH")?).map(|folder| folder.join(name)).find(|path| path.is_file())?,
        _ => name.to_owned(),
    };
    std::fs::metadata(&at).ok().filter(|known| known.len() <= 65_536)?;
    std::fs::read(at).ok()
}

/// Puts an object made under another name at `object`, unless another build, of another process,
/// put one there first: that one is left as it is, since the same C made it and a build may be
/// linking it.
pub(crate) fn place(made: &Path, object: &Path) -> Result<(), String> {
    match std::fs::hard_link(made, object) {
        Ok(()) => {
            let _ = std::fs::remove_file(made);
            Ok(())
        }
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            let _ = std::fs::remove_file(made);
            Ok(())
        }
        Err(_) => match std::fs::rename(made, object) {
            Err(error) if !object.is_file() => Err(format!("cannot write {}: {error}", object.display())),
            _ => Ok(()),
        },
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
        if old && path.extension().is_some_and(|extension| extension == "o" || extension == "a") {
            let _ = std::fs::remove_file(path.with_extension("c"));
            let _ = std::fs::remove_file(&path);
        }
    }
}

/// How long an object of a unit (`units.rs`) is kept after it was last used, and how much the units take at most.
const UNITS_KEPT: std::time::Duration = std::time::Duration::from_secs(5 * DAY);
const UNITS_MOST: u64 = 1 << 30;
const DAY: u64 = 24 * 60 * 60;

/// Goes over the folder of the units, once a day at most: every edit leaves an object there that no build asks for
/// again. Takes away what was not used for `kept`, and of the rest the longest unused until they take less than `most`;
/// never one of the last day, which a build may be about to link. When it last did, the time of the file `swept` says.
pub(crate) fn sweep_units(folder: &Path) {
    sweep(folder, std::time::SystemTime::now(), UNITS_KEPT, UNITS_MOST);
}

fn sweep(folder: &Path, now: std::time::SystemTime, kept: std::time::Duration, most: u64) {
    let day = std::time::Duration::from_secs(DAY);
    let unused = |path: &Path| std::fs::metadata(path).and_then(|meta| Ok((now.duration_since(meta.modified()?).unwrap_or_default(), meta.len()))).ok();
    let stamp = folder.join("swept");
    if unused(&stamp).is_some_and(|(age, _)| age < day) || std::fs::write(&stamp, "").is_err() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    let mut files: Vec<(std::time::Duration, u64, std::path::PathBuf)> = entries.flatten().map(|entry| entry.path()).filter(|path| *path != stamp).filter_map(|path| unused(&path).map(|(age, size)| (age, size, path))).collect();
    files.sort();
    let mut size = 0;
    for (age, bytes, path) in files {
        size += bytes;
        // Asked again: a build may have used it since.
        if age >= day && (age > kept || size > most) && unused(&path).is_some_and(|(now, _)| now >= age) {
            let _ = std::fs::remove_file(&path);
            size -= bytes;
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
    use super::{
        allocator_flags, compile_flags, compile_only, compiler, debug_flags, has_unknown_word, is_clang, judge_flags, made_with, ready_for, release_flags, shell_word, together, Judged, Path, Work,
        GCC_RELEASE, LINKERS, LINKERS_MANY, RELEASE,
    };

    /// The C files of `std` keep their own level whether they are compiled apart or in the program,
    /// and a level given after `--` is left as it is (choice 4066).
    #[test]
    fn the_c_of_std_keeps_its_level() {
        let built = |args: &[&str], code: &str| {
            let mut cc = std::process::Command::new("cc");
            cc.args(args);
            let cc = together(cc, code);
            cc.get_args().map(|arg| arg.to_string_lossy().into_owned()).collect::<Vec<_>>()
        };
        let carries = format!("int a;\n{}int b;\n{}", crate::emit_c::STD_C_BEGIN, crate::emit_c::STD_C_END);
        assert_eq!(built(&["-std=c11", RELEASE, "-c", "a.c"], &carries), ["-std=c11", "-O2", "-c", "a.c"]);
        assert_eq!(built(&["-std=c11", RELEASE, "-c", "a.c", "-O3"], &carries), ["-std=c11", "-O2", "-c", "a.c", "-O3"]);
        assert_eq!(built(&["-std=c11", RELEASE, "-c", "a.c"], "int a;\n"), ["-std=c11", RELEASE, "-c", "a.c"]);
        assert_eq!(built(&["-std=c11", "-O0", "-c", "a.c"], &carries), ["-std=c11", "-O0", "-c", "a.c"]);
        // What GCC is given with sg's own level goes with it; the same flag after `--` stays.
        let with_gcc: Vec<&str> = ["-std=c11", RELEASE].into_iter().chain(GCC_RELEASE.iter().copied()).chain(["-c", "a.c", GCC_RELEASE[0]]).collect();
        assert_eq!(built(&with_gcc, &carries), ["-std=c11", "-O2", "-c", "a.c", GCC_RELEASE[0]]);
        assert_eq!(built(&with_gcc, "int a;\n"), with_gcc);
    }

    /// A release build gives its flags of GCC to a compiler that says it is GCC, whatever its
    /// name, and to no other.
    #[cfg(unix)]
    #[test]
    fn only_gcc_is_given_the_flags_of_gcc() {
        use std::os::unix::fs::PermissionsExt;
        let folder = std::env::temp_dir().join(format!("sg-says-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let says = |name: &str, said: &str| {
            let compiler = folder.join(name);
            std::fs::write(&compiler, format!("#!/bin/sh\nprintf '%s\\n' '{said}'\n")).unwrap();
            std::fs::set_permissions(&compiler, std::fs::Permissions::from_mode(0o755)).unwrap();
            release_flags(&compiler.to_string_lossy())
        };
        assert_eq!(says("cc", "cc (Ubuntu 13.3.0-6ubuntu2~24.04) 13.3.0 Copyright (C) 2023 Free Software Foundation, Inc."), GCC_RELEASE);
        assert_eq!(says("aarch64-linux-gnu-gcc-13", "aarch64-linux-gnu-gcc-13 (Ubuntu 13.3.0) 13.3.0 Copyright (C) 2023 Free Software Foundation, Inc."), GCC_RELEASE);
        assert!(says("c99", "Ubuntu clang version 18.1.3 (1ubuntu1)").is_empty());
        assert!(says("clang-18", "cc (Ubuntu 13.3.0) 13.3.0 Copyright (C) 2023 Free Software Foundation, Inc.").is_empty());
        assert!(release_flags(&folder.join("none").to_string_lossy()).is_empty());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    /// The allocator is compiled for the machine and the level of the program, without its
    /// macros, its headers and what is for a debugger (choice 4067); a value in a word of its own goes
    /// with its flag.
    #[test]
    fn the_allocator_takes_the_flags_of_the_machine() {
        let words = ["-std=c11", RELEASE, "-Wno-psabi", "-o", "p", "p.c", "-lm", "-pthread", "-arch", "x86_64", "-D", "malloc=mine", "-DN=1", "-I", "/opt/include", "-I/usr/x", "-include", "a.h", "-isysroot", "/sdk", "-g", "-march=native", "-framework", "Cocoa", "-Wall", "-fexceptions"];
        let kept: Vec<String> = allocator_flags(words.iter().map(std::ffi::OsStr::new)).iter().map(|flag| flag.to_string_lossy().into_owned()).collect();
        assert_eq!(kept, ["-std=c11", "-O2", "-pthread", "-arch", "x86_64", "-isysroot", "/sdk", "-march=native"]);
        let kept: Vec<String> = compile_only(["-D", "N", "-framework", "Cocoa", "-I", "x", "p.c"].iter().map(std::ffi::OsStr::new)).iter().map(|flag| flag.to_string_lossy().into_owned()).collect();
        assert_eq!(kept, ["-D", "N", "-I", "x"]);
    }

    /// `sg` brings the allocator, made by the C compiler that was there when it was built, and what a build for release gives reaches
    /// it with no flag besides those it was made with (choice 4620). An `sg` built without a C compiler brings none.
    #[test]
    fn the_allocator_sg_brings_fits_here() {
        let compiler = compiler().expect("a C compiler");
        let words = [vec!["-std=c11".to_string(), RELEASE.to_string()], release_flags(&compiler), vec!["-ffp-contract=off".to_string(), "-Wno-psabi".to_string()], compile_flags(false, true), vec!["p.c".to_string(), "-lm".to_string()]].concat();
        let words: Vec<&str> = words.iter().map(String::as_str).chain((!cfg!(windows)).then_some("-pthread")).collect();
        let flags = allocator_flags(words.iter().map(std::ffi::OsStr::new));
        assert!(flags.iter().all(|flag| crate::allocator::OWN.iter().any(|own| flag == own)), "{flags:?}");
        let ready = crate::mimalloc::READY;
        assert_eq!(ready.len(), 1, "the build of `sg` says why it brings none");
        assert!(ready_for(compiler.as_ref(), &flags).is_some(), "it was made for {}", ready[0].place);
    }

    /// Every flag whose value is a word of its own keeps it where a file is compiled alone, for the C
    /// of `std` and for the allocator, and the flag after it stays a flag (choice 4557).
    #[test]
    fn a_value_goes_with_its_flag() {
        let words = |flags: Vec<std::ffi::OsString>| flags.iter().map(|flag| flag.to_string_lossy().into_owned()).collect::<Vec<_>>();
        for (given, allocator) in [
            (["--param", "inline-unit-growth=50"], true),
            (["--sysroot", "/sdk"], true),
            (["-B", "/opt/bin"], true),
            (["-Xassembler", "--noexecstack"], true),
            (["-mllvm", "-inline-threshold=50"], true),
            (["-F", "/opt/frameworks"], false),
            (["-iframework", "/opt/frameworks"], false),
            (["-iprefix", "/opt/"], false),
            (["-iwithprefix", "include"], false),
            (["-iwithprefixbefore", "include"], false),
            (["-Xclang", "-Wno-unused"], false),
            (["-Xpreprocessor", "-DN=1"], false),
        ] {
            let build = [&["-std=c11"][..], &given, &["-pthread"]].concat();
            assert_eq!(words(compile_only(build.iter().map(std::ffi::OsStr::new))), build);
            let expected = if allocator { build.clone() } else { vec!["-std=c11", "-pthread"] };
            assert_eq!(words(allocator_flags(build.iter().map(std::ffi::OsStr::new))), expected);
        }
    }

    /// What only the linker reads goes with all the words it has, and the flag after it stays. A word nothing is known of may be the
    /// value of the flag before it.
    #[test]
    fn the_words_of_the_linker_go_with_their_flag() {
        let words = |flags: Vec<std::ffi::OsString>| flags.iter().map(|flag| flag.to_string_lossy().into_owned()).collect::<Vec<_>>();
        for (flag, values) in LINKERS.iter().map(|flag| (*flag, 1)).chain(LINKERS_MANY.iter().copied()) {
            let given = [&["-O2", flag][..], &["x"].repeat(values), &["-DN=1"]].concat();
            assert_eq!(words(compile_only(given.iter().map(std::ffi::OsStr::new))), ["-O2", "-DN=1"], "{flag}");
            assert!(!has_unknown_word(given.iter().map(std::ffi::OsStr::new)), "{flag}");
        }
        let work = Work::new().unwrap();
        let object = work.path().join("more.o");
        std::fs::write(&object, "an object").unwrap();
        assert!(!has_unknown_word([std::ffi::OsStr::new("-lm"), object.as_os_str()].into_iter()));
        assert!(has_unknown_word(["-unheard-of", "value", "-lm"].into_iter().map(std::ffi::OsStr::new)));
    }

    /// An object is another one where a file is that the compiler reads besides the C: one a flag names, one of the folder of
    /// `-B`, and the script that stands for the compiler.
    #[cfg(unix)]
    #[test]
    fn what_the_compiler_reads_besides_is_in_the_key() {
        use std::os::unix::fs::PermissionsExt;
        let work = Work::new().unwrap();
        let (tools, named, script) = (work.path().join("tools"), work.path().join("flags.specs"), work.path().join("cc.sh"));
        std::fs::create_dir(&tools).unwrap();
        let write = |path: &Path, text: &str| std::fs::write(path, text).unwrap();
        let of_script = |flags: &str| {
            write(&script, &format!("#!/bin/sh\necho 'cc (GCC) 13.3.0'\nexit 0\nexec gcc {flags} \"$@\"\n"));
            std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        };
        let key = || {
            let flags = [format!("-specs={}", named.display()), "-B".to_string(), tools.display().to_string()].map(std::ffi::OsString::from);
            crate::sha256::hex(&made_with(script.as_os_str(), &flags).unwrap().finish())
        };
        write(&named, "one");
        write(&tools.join("as"), "one");
        of_script("");
        let first = key();
        assert_eq!(first, key());
        write(&named, "two");
        let second = key();
        write(&tools.join("ld"), "one");
        let third = key();
        of_script("-m32");
        let fourth = key();
        let mut keys = vec![first, second, third, fourth];
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), 4);
    }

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

    /// What no build used for days goes, the longest unused goes where all of it is too much, and what was used today stays.
    #[test]
    fn old_units_are_taken_away() {
        let folder = super::Work::new().unwrap();
        let now = std::time::SystemTime::now();
        let days = |n: u64| std::time::Duration::from_secs(n * super::DAY);
        // The time of `swept` is that of the disk, a little after `now`.
        let later = |n: u64| now + days(n) + std::time::Duration::from_secs(60);
        let file = |name: &str, used: std::time::SystemTime, bytes: usize| {
            let path = folder.path().join(name);
            std::fs::write(&path, vec![0u8; bytes]).unwrap();
            std::fs::File::options().write(true).open(&path).unwrap().set_modified(used).unwrap();
        };
        let left = || {
            let mut names: Vec<String> = std::fs::read_dir(folder.path()).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).filter(|name| name != "swept").collect();
            names.sort();
            names
        };
        for (name, unused) in [("a.o", 0), ("b.o", 2), ("c.o", 4), ("d.o", 6), ("d.txt", 6), (".e.12-0.o", 6)] {
            file(name, now - days(unused), 100);
        }
        super::sweep(folder.path(), now, days(5), 1000);
        assert_eq!(left(), ["a.o", "b.o", "c.o"]);
        // Once a day.
        file("f.o", now - days(9), 100);
        super::sweep(folder.path(), now, days(5), 1000);
        assert_eq!(left(), ["a.o", "b.o", "c.o", "f.o"]);
        super::sweep(folder.path(), later(1), days(5), 250);
        assert_eq!(left(), ["a.o", "b.o"]);
        // What was used today stays, however much it is.
        file("g.o", now + days(2), 5000);
        super::sweep(folder.path(), later(2), days(5), 250);
        assert_eq!(left(), ["g.o"]);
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
