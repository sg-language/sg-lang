//! The front of a program's C out of the preprocessor (choice 4612): the runtime and the headers of the system, which the C of every
//! edit begins with. The C compiler's own preprocessor reads it once, and the cache keeps what comes out, with the macros there are at
//! its end; what is made for the program goes on from there and is read by `sg` itself (`macros.rs`).
//!
//! A file of the cache is named by the sum of the front, the compiler and its flags, and holds which headers were taken in, each with
//! its size and its time as the note of a build has them (`unchanged.rs`). The folders they lie in stand there as well, since a
//! runtime asks whether a header is there (`__has_include`): one that is installed later changes the time of its folder.

use crate::unchanged::{line, SETTLED};
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A front out of the preprocessor, as the file of the cache has it: a line with the sum of the rest, how many lines follow that say
/// what it was made from, and how long the list of macros is; those lines, the macros and the text.
pub(crate) struct Front {
    file: Vec<u8>,
    /// Where the macros begin, and where the text.
    parts: (usize, usize),
    /// The headers that were taken in and the folders they lie in.
    pub(crate) taken_in: BTreeSet<PathBuf>,
}

impl Front {
    /// The front `text` for a compiler and its flags, from the cache or through the preprocessor now, which works in the folder `work`.
    /// `lines`: with the marks of lines. None where there is no cache, or where the preprocessor has something to say of it.
    pub(crate) fn of(compiler: &OsStr, flags: &[OsString], text: &str, lines: bool, work: &Path) -> Option<Front> {
        let folder = crate::cc::kept_folder("front").ok()?;
        let mut sum = crate::cc::made_with(compiler, flags).ok()?;
        crate::unchanged::environment(|part| {
            sum.update(part);
            sum.update(&[0]);
        });
        // A folder of headers may be named from the folder the build is in.
        sum.update(std::env::current_dir().ok().filter(|_| flags.iter().any(|flag| names_a_folder(flag))).unwrap_or_default().as_os_str().as_encoded_bytes());
        sum.update(if lines { b"\0lines\0" } else { b"\0plain\0" });
        sum.update(text.as_bytes());
        let path = folder.join(format!("{}.txt", crate::sha256::hex(&sum.finish()[..16])));
        let kept = crate::units::kept(&path).then(|| Front::read(&path)).flatten();
        kept.or_else(|| Front::made(compiler, flags, text, lines, work, &path))
    }

    /// The macros there are at its end, as `-dM` lists them.
    pub(crate) fn macros(&self) -> &[u8] {
        &self.file[self.parts.0..self.parts.1]
    }

    pub(crate) fn text(&self) -> &[u8] {
        &self.file[self.parts.1..]
    }

    /// What a file of the cache holds, if it is whole and all it was made from is still what it was.
    fn read(path: &Path) -> Option<Front> {
        let file = std::fs::read(path).ok()?;
        let mut at = 0;
        let mut next = || {
            let length = file[at..].iter().position(|b| *b == b'\n')?;
            at += length + 1;
            std::str::from_utf8(&file[at - length - 1..at - 1]).ok()
        };
        let head: Vec<&str> = next()?.split(' ').collect();
        let [sum, count, macros] = head[..] else { return None };
        let mut taken_in = BTreeSet::new();
        for _ in 0..count.parse::<usize>().ok()? {
            let was = next()?;
            let from = Path::new(was.splitn(4, ' ').nth(3)?);
            if line(from).as_deref() != Some(was) {
                return None;
            }
            taken_in.insert(from.to_owned());
        }
        let parts = (at, at.checked_add(macros.parse().ok()?).filter(|end| *end <= file.len())?);
        (summed(&file[sum.len()..]) == sum).then_some(Front { file, parts, taken_in })
    }

    /// Sends it through the preprocessor and keeps what comes out as the file `path` of the cache. The macros are asked for at the same
    /// time, by themselves: beside the text no preprocessor tells which of them are left at the end.
    fn made(compiler: &OsStr, flags: &[OsString], text: &str, lines: bool, work: &Path, path: &Path) -> Option<Front> {
        let began = std::time::SystemTime::now();
        let [given, out, rule, list] = ["front.c", "front.i", "front.d", "macros.txt"].map(|name| work.join(name));
        std::fs::write(&given, text).ok()?;
        let asked = |what: &[&str], out: &Path| {
            let mut ask = Command::new(compiler);
            ask.args(flags).arg("-E").args(what).arg("-o").arg(out).arg(&given).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
            ask
        };
        let mut macros = asked(&["-dM"], &list).spawn().ok()?;
        let text = asked(if lines { &[] } else { &["-P"] }, &out).args(["-MD", "-MF"]).arg(&rule).status();
        let macros = macros.wait();
        if ![text, macros].into_iter().all(|ran| ran.is_ok_and(|ran| ran.success())) {
            return None;
        }
        let (macros, text) = (std::fs::read(&list).ok()?, std::fs::read(&out).ok()?);
        let headers: Vec<PathBuf> = taken_in(&std::fs::read_to_string(&rule).ok()?).into_iter().filter(|file| *file != given).collect();
        let folders = headers.iter().filter_map(|header| header.parent()).map(|folder| if folder.as_os_str().is_empty() { PathBuf::from(".") } else { folder.to_owned() });
        let taken_in: BTreeSet<PathBuf> = folders.chain(headers.iter().cloned()).collect();
        let mut file = format!(" {} {}\n", taken_in.len(), macros.len()).into_bytes();
        let known = known(&taken_in, began);
        known.iter().flatten().for_each(|line| file.extend_from_slice(format!("{line}\n").as_bytes()));
        let from = file.len();
        file.extend_from_slice(&macros);
        file.extend_from_slice(&text);
        let sum = summed(&file);
        file.splice(0..0, sum.bytes());
        let from = from + sum.len();
        if known.is_some() && crate::cc::write_new(path, &file).is_ok() {
            path.parent().into_iter().for_each(crate::cc::sweep_units);
        }
        Some(Front { file, parts: (from, from + macros.len()), taken_in })
    }
}

/// What a file of the cache says of each file and folder. None where one of them could be another by now with the same time, or has a
/// name that is no line of text.
fn known(taken_in: &BTreeSet<PathBuf>, began: std::time::SystemTime) -> Option<Vec<String>> {
    let settled = began.checked_sub(SETTLED)?;
    let is_settled = |path: &Path| std::fs::metadata(path).and_then(|known| known.modified()).is_ok_and(|written| written < settled);
    taken_in.iter().map(|path| line(path).filter(|line| is_settled(path) && !line.contains('\n'))).collect()
}

/// Whether a flag may name a folder or a file the preprocessor reads.
fn names_a_folder(flag: &OsStr) -> bool {
    let flag = flag.to_string_lossy();
    ["-I", "-i", "-B", "--sysroot", "--include"].iter().any(|start| flag.starts_with(start))
}

/// A quick sum of what a file of the cache holds: it tells one a machine that lost its power left half written.
fn summed(bytes: &[u8]) -> String {
    let mut sum = crate::units::Quick::default();
    std::hash::Hasher::write(&mut sum, bytes);
    format!("{:016x}", std::hash::Hasher::finish(&sum))
}

/// The files in a rule a C compiler wrote for `make`: `units.i: units.c /usr/include/stdio.h \` and on in the next line. In a name a
/// space and a `#` have a backslash before them, and a `$` is written twice.
pub(crate) fn taken_in(rule: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut name = String::new();
    let mut letters = rule.split_once(": ").map_or("", |(_, files)| files).chars().chain(['\n']).peekable();
    while let Some(letter) = letters.next() {
        match (letter, letters.peek()) {
            ('\\', Some('\n' | '\r')) => {}
            ('\\', Some(' ' | '#')) | ('$', Some('$')) => name.extend(letters.next()),
            (' ' | '\n' | '\r' | '\t', _) if name.is_empty() => {}
            (' ' | '\n' | '\r' | '\t', _) => files.push(PathBuf::from(std::mem::take(&mut name))),
            _ => name.push(letter),
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the cache holds is taken while the headers and their folders stand as they were, and only where the file is whole.
    #[cfg(unix)]
    #[test]
    fn a_front_is_kept_while_its_headers_stand() {
        use std::time::{Duration, SystemTime};
        let Ok(compiler) = crate::cc::compiler() else { return };
        let work = crate::cc::Work::new().unwrap();
        let (headers, path) = (work.path().join("headers"), work.path().join("kept.txt"));
        let header = headers.join("own.h");
        std::fs::create_dir(&headers).unwrap();
        let write = |file: &str, text: &str, seconds: u64| {
            std::fs::write(headers.join(file), text).unwrap();
            for path in [&headers.join(file), &headers] {
                std::fs::File::open(path).unwrap().set_modified(SystemTime::now() - Duration::from_secs(seconds)).unwrap();
            }
        };
        let flags = [OsString::from(format!("-I{}", headers.display()))];
        let made = || Front::made(compiler.as_ref(), &flags, "#include <own.h>\n#define TWO ONE ONE\nint a = ONE;\n", false, work.path(), &path).unwrap();
        let says = |front: &Front, text: &str| String::from_utf8_lossy(front.text()).contains(text);
        write("own.h", "#define ONE 1\n", 60);
        let first = made();
        let second = Front::read(&path).expect("it is kept");
        assert!(says(&first, "int a = 1;") && String::from_utf8_lossy(first.macros()).contains("#define TWO ONE ONE\n"));
        assert_eq!((first.text(), first.macros(), &first.taken_in), (second.text(), second.macros(), &second.taken_in));
        assert!(first.taken_in.contains(&headers) && first.taken_in.contains(&header));
        write("own.h", "#define ONE 2\n", 50);
        assert!(Front::read(&path).is_none(), "the header is another");
        assert!(says(&made(), "int a = 2;") && Front::read(&path).is_some_and(|front| says(&front, "int a = 2;")));
        write("more.h", "", 40);
        assert!(Front::read(&path).is_none(), "its folder has a header more");
        made();
        let whole = std::fs::read(&path).unwrap();
        for half in [whole[..whole.len() - 1].to_vec(), whole[..90].to_vec(), Vec::new(), [&whole[..whole.len() - 1], b"?"].concat()] {
            std::fs::write(&path, half).unwrap();
            assert!(Front::read(&path).is_none(), "the file is not whole");
        }
        // One that is written while it is read may be another with the same time.
        std::fs::remove_file(&path).unwrap();
        write("own.h", "#define ONE 3\n", 0);
        assert!(says(&made(), "int a = 3;") && !path.exists());
    }

    /// What a C compiler writes of the files it took in, read as `make` reads it.
    #[test]
    fn the_files_of_a_rule_are_read() {
        let files = |rule: &str| taken_in(rule).iter().map(|file| file.to_string_lossy().into_owned()).collect::<Vec<_>>();
        assert_eq!(files("units.i: units.c /usr/include/stdio.h \\\n /usr/include/x86_64-linux-gnu/bits/types.h \\\n  /opt/a\\ b/c\\#1/d$$.h\n"), ["units.c", "/usr/include/stdio.h", "/usr/include/x86_64-linux-gnu/bits/types.h", "/opt/a b/c#1/d$.h"]);
        assert_eq!(files("C:\\work\\units.i: C:\\work\\units.c \\\r\n  C:\\Program\\ Files\\ucrt\\stdio.h\r\n"), ["C:\\work\\units.c", "C:\\Program Files\\ucrt\\stdio.h"]);
        assert!(files("").is_empty() && files("units.i:\n").is_empty());
    }
}
