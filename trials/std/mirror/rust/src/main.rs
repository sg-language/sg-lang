//! `mirror` in Rust, on `std::fs`, `walkdir` and `sha2` (choice 4325). See ../../sg/mirror.sg for what it does and what it
//! prints.

use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, ErrorKind, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use sha2::{Digest, Sha256};
use walkdir::WalkDir;

type Outcome<T> = Result<T, Box<dyn Error>>;

/// Keeps a folder the same as another, by what the files hold.
#[derive(Parser)]
#[command(name = "mirror")]
struct Options {
    /// Change nothing, and tell what would be
    #[arg(short = 'n', long)]
    dry_run: bool,
    /// Print each file that is copied or deleted
    #[arg(short, long)]
    verbose: bool,
    /// Pass over the files and folders of this name; may be given again
    #[arg(short = 'x', long, value_name = "NAME")]
    exclude: Vec<String>,
    /// The folder to keep
    copy: PathBuf,
    /// The folders it is to be the same as, one after another
    #[arg(required = true)]
    sources: Vec<PathBuf>,
}

#[derive(PartialEq)]
enum State {
    Same,
    New,
    Changed,
}

/// A file of the source, by its name below it.
struct Entry {
    name: String,
    sha256: String,
    state: State,
}

struct Found {
    entries: Vec<Entry>,
    bytes: u64,
    passed: u64,
}

/// The SHA-256 of what a file holds, and how many bytes that is.
fn sum_of(path: &Path, buffer: &mut [u8]) -> io::Result<(String, u64)> {
    let mut file = File::open(path)?;
    let mut sha256 = Sha256::new();
    let mut bytes = 0;
    loop {
        match file.read(buffer)? {
            0 => return Ok((hex::encode(sha256.finalize()), bytes)),
            got => {
                sha256.update(&buffer[..got]);
                bytes += got as u64;
            }
        }
    }
}

/// Every file of `source`, in the order of the names in each folder.
fn find(source: &Path, excluded: &HashSet<&str>) -> Outcome<Found> {
    let mut found = Found { entries: Vec::new(), bytes: 0, passed: 0 };
    let mut buffer = vec![0; 65536];
    let mut walk = WalkDir::new(source).min_depth(1).sort_by_file_name().into_iter();
    while let Some(entry) = walk.next() {
        let entry = entry?;
        let kind = entry.file_type();
        if entry.file_name().to_str().is_some_and(|name| excluded.contains(name)) {
            found.passed += 1;
            if kind.is_dir() {
                walk.skip_current_dir();
            }
        } else if kind.is_file() {
            let name = entry.path().strip_prefix(source)?;
            let name = name.to_str().ok_or_else(|| format!("a name that is not a text: {}", name.display()))?;
            if name.contains('\n') {
                return Err(format!("a name with a line break in it: {name}").into());
            }
            let (sha256, bytes) = sum_of(entry.path(), &mut buffer)?;
            found.bytes += bytes;
            found.entries.push(Entry { name: name.to_string(), sha256, state: State::New });
        } else if !kind.is_dir() {
            found.passed += 1;
        }
    }
    Ok(found)
}

/// The names and the sums of a manifest; none where there is no such file.
fn manifest_at(path: &Path) -> Outcome<HashMap<String, String>> {
    let mut known = HashMap::new();
    let file = match File::open(path) {
        Ok(file) => file,
        Err(cause) if cause.kind() == ErrorKind::NotFound => return Ok(known),
        Err(cause) => return Err(cause.into()),
    };
    for (number, line) in BufReader::with_capacity(65536, file).lines().enumerate() {
        match line?.split_once("  ") {
            Some((sha256, name)) if sha256.len() == 64 && !name.is_empty() => {
                known.insert(name.to_string(), sha256.to_string());
            }
            _ => return Err(format!("{}, line {}: not a SHA-256, two spaces and a name", path.display(), number + 1).into()),
        }
    }
    Ok(known)
}

fn write_manifest(path: &Path, fresh: &Path, entries: &[Entry]) -> io::Result<()> {
    let mut writer = BufWriter::with_capacity(65536, File::create(fresh)?);
    for entry in entries {
        writeln!(writer, "{}  {}", entry.sha256, entry.name)?;
    }
    writer.flush()?;
    fs::rename(fresh, path)
}

/// Where a name lies in the copy, which it may not lead out of.
fn inside(folder: &Path, name: &str) -> Outcome<PathBuf> {
    if Path::new(name).components().all(|part| matches!(part, Component::Normal(_))) {
        return Ok(folder.join(name));
    }
    Err(format!("a name that leads out of the folder: {name}").into())
}

/// Deletes a file of the copy, and each folder it was the last one in. One that is not there was deleted by a run that was
/// stopped.
fn delete_from(copy: &Path, name: &str) -> Outcome<()> {
    match fs::remove_file(inside(copy, name)?) {
        Err(cause) if cause.kind() != ErrorKind::NotFound => return Err(cause.into()),
        _ => {}
    }
    for folder in Path::new(name).ancestors().skip(1).filter(|folder| !folder.as_os_str().is_empty()) {
        match fs::remove_dir(copy.join(folder)) {
            Err(cause) if cause.kind() == ErrorKind::DirectoryNotEmpty => return Ok(()),
            Err(cause) if cause.kind() != ErrorKind::NotFound => return Err(cause.into()),
            _ => {}
        }
    }
    Ok(())
}

fn copy_into(copy: &Path, source: &Path, name: &str, fresh: &Path) -> Outcome<()> {
    let place = inside(copy, name)?;
    if let Some(folder) = place.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::copy(source.join(name), fresh)?;
    Ok(fs::rename(fresh, place)?)
}

/// A path with something added to its last name.
fn beside(path: &Path, ending: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(ending);
    name.into()
}

fn mirror(source: &Path, options: &Options, excluded: &HashSet<&str>) -> Outcome<()> {
    let copy = &options.copy;
    let (manifest, fresh) = (beside(copy, ".sha256"), beside(copy, ".new"));
    let mut found = find(source, excluded)?;
    let mut known = manifest_at(&manifest)?;
    let (mut added, mut changed) = (0, 0);
    for entry in &mut found.entries {
        // What is left in `known` in the end is gone.
        match known.remove(&entry.name) {
            None => added += 1,
            Some(sha256) if sha256 == entry.sha256 => entry.state = State::Same,
            Some(_) => {
                entry.state = State::Changed;
                changed += 1;
            }
        }
    }
    let mut gone: Vec<String> = known.into_keys().collect();
    gone.sort_unstable();
    let mut out = BufWriter::with_capacity(65536, io::stdout().lock());
    if !options.dry_run {
        fs::create_dir_all(copy)?;
        // What a run that was stopped left there.
        let _ = fs::remove_file(&fresh);
    }
    for name in &gone {
        if options.verbose {
            writeln!(out, "- {name}")?;
        }
        if !options.dry_run {
            delete_from(copy, name)?;
        }
    }
    for entry in found.entries.iter().filter(|entry| entry.state != State::Same) {
        if options.verbose {
            writeln!(out, "{} {}", if entry.state == State::New { "+" } else { "~" }, entry.name)?;
        }
        if !options.dry_run {
            copy_into(copy, source, &entry.name, &fresh)?;
        }
    }
    if !options.dry_run {
        write_manifest(&manifest, &fresh, &found.entries)?;
    }
    let files = found.entries.len();
    writeln!(out, "files {files}\nbytes {}\nsame {}\nnew {added}\nchanged {changed}", found.bytes, files - added - changed)?;
    writeln!(out, "gone {}\npassed over {}", gone.len(), found.passed)?;
    Ok(out.flush()?)
}

fn main() -> ExitCode {
    let options = Options::parse();
    let excluded: HashSet<&str> = options.exclude.iter().map(String::as_str).collect();
    for source in &options.sources {
        if let Err(cause) = mirror(source, &options, &excluded) {
            eprintln!("mirror: {cause}");
            return ExitCode::from(1);
        }
    }
    ExitCode::SUCCESS
}
