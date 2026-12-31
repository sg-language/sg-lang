//! A build of a program with nothing changed (choice 4610). Beside the objects of units (`units.rs`) the cache keeps a note of the
//! last build of each program: what it was made from, and which file it wrote. A build that is made from the same, whose program still
//! lies where that one put it, is done once the sources are read: nothing is checked, compiled or linked again.
//!
//! The sources are read as in every build, and their text is a part of the sum the note begins with, so that no file that came, went or
//! was written since is missed. What is known only once a program was built stands in the note, each file with its size and its time:
//! those of `embed`, the headers of C, the program's own files of C and the libraries it links. A build with something in it that a
//! note could not tell of leaves none, and the next one is whole: a flag for the linker, a library that is not found again, something
//! the C compiler said, a file written while it was built.

use crate::sha256::{hex, Sha256};
use crate::source::Sources;
use crate::units::Built;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// The variables of the environment by which a C compiler and a linker make something else of the same, besides those
/// `cc::made_with` looks at.
const VARIABLES: [&str; 18] = [
    "PATH", "CPATH", "C_INCLUDE_PATH", "LIBRARY_PATH", "LD_LIBRARY_PATH", "LD_RUN_PATH", "LDEMULATION", "GNUTARGET", "SOURCE_DATE_EPOCH", "DEPENDENCIES_OUTPUT", "SUNPRO_DEPENDENCIES", "SDKROOT",
    "DEVELOPER_DIR", "TOOLCHAINS", "MACOSX_DEPLOYMENT_TARGET", "INCLUDE", "LIB", "LIBPATH",
];

/// Gives `add` what each of them says.
pub(crate) fn environment(mut add: impl FnMut(&[u8])) {
    VARIABLES.iter().for_each(|name| add(std::env::var_os(name).unwrap_or_default().as_encoded_bytes()));
}

/// How long a file must have stood as it is when a build begins for its time to tell it: one written while the build read it may
/// have the time of what was read, where the disk keeps times in whole seconds.
pub(crate) const SETTLED: Duration = Duration::from_secs(2);

/// Who the C compiler of a program is, asked while the sources are read.
pub struct Asked(std::thread::JoinHandle<Option<(String, Sha256)>>);

impl Asked {
    /// That of a build with the flags of C given after `--`.
    pub fn new(static_program: bool, flags: &[String]) -> Asked {
        let flags: Vec<OsString> = flags.iter().map(Into::into).collect();
        Asked(std::thread::spawn(move || {
            let compiler = crate::cc::compiler_of(static_program).ok()?;
            let sum = crate::cc::made_with(compiler.as_ref(), &flags).ok()?;
            Some((compiler, sum))
        }))
    }
}

/// A build of a program and the note the cache has, or gets, of it.
pub struct Build {
    began: SystemTime,
    compiler: String,
    /// The sum of all it is made from that is known before the program is checked.
    sum: String,
    out: PathBuf,
    note: PathBuf,
}

impl Build {
    /// `sources` built to the program `out` in the way the words `how` say, with the flags of C given after `--`; it `began` before
    /// a source was read. None where no note could tell whether it has to be built again.
    pub fn of(asked: Asked, sources: &Sources, out: &Path, how: &[&str], flags: &[String], began: SystemTime) -> Option<Build> {
        let (compiler, mut sum) = asked.0.join().ok().flatten()?;
        let words: Vec<OsString> = flags.iter().map(Into::into).collect();
        // On Windows the DLLs of the folders of `-L` are copied beside the program.
        if crate::cc::compile_only(words.iter().map(OsString::as_os_str)) != words || cfg!(windows) && !sources.lib_dirs.is_empty() {
            return None;
        }
        let out = std::path::absolute(out).ok()?;
        let itself = std::env::current_exe().ok()?;
        let mut add = |part: &[u8]| {
            sum.update(&(part.len() as u64).to_le_bytes());
            sum.update(part);
        };
        add(b"note 1");
        add(line(&itself)?.as_bytes());
        // The program names its files as they are written, and where they lie.
        add(std::env::current_dir().ok()?.as_os_str().as_encoded_bytes());
        add(out.as_os_str().as_encoded_bytes());
        how.iter().for_each(|word| add(word.as_bytes()));
        environment(&mut add);
        sources.told(&mut add);
        let folder = crate::cc::kept_folder("built").ok()?;
        let mut name = Sha256::default();
        name.update(out.as_os_str().as_encoded_bytes());
        let note = folder.join(format!("{}.txt", hex(&name.finish()[..16])));
        Some(Build { began, compiler, sum: hex(&sum.finish()), out, note })
    }

    /// Whether the last build here was this one, its program lies where it put it, and nothing else it was made from has changed.
    pub fn stands(&self) -> bool {
        let Ok(note) = std::fs::read_to_string(&self.note) else { return false };
        let Some((files, objects)) = note.strip_prefix(&self.sum).and_then(|rest| rest.strip_prefix('\n')?.split_once("\n\n")) else { return false };
        let same = |was: &str| match was.strip_prefix(ABSENT) {
            Some(path) => !Path::new(path).exists(),
            None => was.splitn(4, ' ').nth(3).and_then(|path| line(Path::new(path))).is_some_and(|now| now == was),
        };
        // The objects are not cleared away as unused while the program is built, though none is asked for.
        files.lines().all(same) && {
            objects.lines().for_each(|object| _ = crate::units::kept(Path::new(object)));
            true
        }
    }

    /// Takes the note: the program was built of `units` and the objects `besides`, and links `libs`.
    pub fn done(&self, sources: &Sources, units: &Built, besides: &[PathBuf], libs: &[String]) {
        let Some(text) = self.text(sources, units, besides, libs) else { return };
        if crate::cc::write_new(&self.note, text.as_bytes()).is_ok() {
            self.note.parent().into_iter().for_each(crate::cc::sweep_units);
        }
    }

    fn text(&self, sources: &Sources, units: &Built, besides: &[PathBuf], libs: &[String]) -> Option<String> {
        let mut lines = vec![self.sum.clone(), line(&self.out)?];
        // What a debugger reads of the program lies beside it on macOS and Windows.
        let name = self.out.file_name()?;
        let beside = match cfg!(windows) {
            true => self.out.with_extension("pdb"),
            false => self.out.with_file_name(format!("{}.dSYM", name.to_str()?)).join("Contents/Resources/DWARF").join(name),
        };
        lines.extend(line(&beside).filter(|_| cfg!(any(windows, target_os = "macos"))));
        let mut files: Vec<PathBuf> = units.headers.iter().cloned().collect();
        files.extend(sources.embedded.lock().ok()?.iter().cloned());
        for lib in libs {
            let (there, absent) = self.library(lib.strip_prefix("-l")?, sources, units)?;
            files.extend(there);
            lines.extend(absent.iter().filter_map(|path| path.to_str()).map(|path| format!("{ABSENT}{path}")));
        }
        let settled = self.began.checked_sub(SETTLED)?;
        for file in files {
            std::fs::metadata(&file).and_then(|known| known.modified()).ok().filter(|written| *written < settled)?;
            lines.push(line(&file)?);
        }
        lines.push(String::new());
        // What the cache could not keep, an object with files the assembler takes in, may be another in the next build.
        let cache = self.note.parent()?.parent()?;
        for object in units.objects().iter().chain(besides).filter(|object| object.extension() != Some(OsStr::new("c"))) {
            lines.push(object.to_str().filter(|_| object.starts_with(cache))?.to_string());
        }
        let text = lines.join("\n") + "\n";
        // A name with the end of a line in it would be read as two.
        (text.lines().count() == lines.len()).then_some(text)
    }

    /// Where the library `name` may have been linked from: the files that are there, one at least, and those of the folders of `-L`
    /// that are not.
    fn library(&self, name: &str, sources: &Sources, units: &Built) -> Option<(Vec<PathBuf>, Vec<PathBuf>)> {
        let endings: &[&str] = match () {
            () if cfg!(windows) => return None,
            () if sources.static_program => &["a"],
            () if cfg!(target_os = "macos") => &["dylib", "tbd", "a"],
            () => &["so", "a"],
        };
        let names: Vec<String> = endings.iter().map(|ending| format!("lib{name}.{ending}")).collect();
        let given = sources.lib_dirs.iter().flat_map(|dir| names.iter().map(|name| dir.join(name)));
        let (mut there, absent): (Vec<PathBuf>, Vec<PathBuf>) = given.partition(|path| path.is_file());
        // `musl-gcc` names the files of the system's own C library, which it does not link.
        if !sources.static_program {
            there.extend(names.iter().filter_map(|name| crate::cc::linked_from(self.compiler.as_ref(), name)));
        }
        // Apple's libraries stand in the SDK its headers are in.
        let sdk = units.headers.iter().find_map(|header| Some(header.to_str()?.split_once("/usr/include/")?.0));
        there.extend(sdk.filter(|_| cfg!(target_os = "macos")).map(|sdk| PathBuf::from(format!("{sdk}/usr/lib/lib{name}.tbd"))).filter(|path| path.is_file()));
        (!there.is_empty()).then_some((there, absent))
    }
}

/// How a line of a note begins that says that there is no such file.
const ABSENT: &str = "no file ";

/// What a note says of a file, or of a folder of headers: its size, when it was written, in nanoseconds since 1970, and who may run
/// it, before its name. None for one that is not there or whose name is no text.
pub(crate) fn line(path: &Path) -> Option<String> {
    let known = std::fs::metadata(path).ok().filter(|known| known.is_file() || known.is_dir())?;
    #[cfg(unix)]
    let mode = std::os::unix::fs::PermissionsExt::mode(&known.permissions());
    #[cfg(not(unix))]
    let mode = 0;
    let written = known.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_nanos();
    Some(format!("{} {written} {mode:o} {}", known.len(), path.to_str()?))
}
