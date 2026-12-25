//! `files` in Rust, on `std::fs` and `std::io` (choice 4321). See ../../sg/files.sg for the ways of using it and what it
//! prints.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage: files small FOLDER TIMES | write COUNT SIZE OUT | lines FILE TIMES | write-lines COUNT WIDTH OUT | filter WORD | random FILE COUNT SIZE any|rising | copy FOLDER OUT | list FOLDER TIMES | walk FOLDER TIMES | info FOLDER TIMES | tree COUNT DEPTH OUT | save COUNT SIZE OUT | root FOLDER TIMES | async FOLDER TASKS TIMES";

fn names_of(folder: &str) -> io::Result<Vec<String>> {
    let text = fs::read_to_string(Path::new(folder).join("files.txt"))?;
    Ok(text.lines().map(str::to_string).collect())
}

fn paths_of(folder: &str) -> io::Result<Vec<PathBuf>> {
    let base = Path::new(folder).join("files");
    Ok(names_of(folder)?.iter().map(|name| base.join(name)).collect())
}

fn letters(length: usize) -> String {
    ('a'..='z').cycle().take(length).collect()
}

fn small(folder: &str, times: u64) -> io::Result<()> {
    let paths = paths_of(folder)?;
    let (mut files, mut bytes) = (0u64, 0);
    for _ in 0..times {
        for path in &paths {
            let text = fs::read_to_string(path)?;
            files += 1;
            bytes += text.len();
        }
    }
    println!("files {files}\nbytes {bytes}");
    Ok(())
}

fn write(count: u64, size: usize, out: &str) -> io::Result<()> {
    let text = letters(size + 26);
    let mut folder = PathBuf::new();
    for i in 0..count {
        if i % 100 == 0 {
            folder = Path::new(out).join((i / 100).to_string());
            fs::create_dir_all(&folder)?;
        }
        let start = (i % 26) as usize;
        fs::write(folder.join(format!("{i}.txt")), &text[start..start + size])?;
    }
    println!("files {count}");
    Ok(())
}

fn lines(path: &str, times: u64) -> io::Result<()> {
    let (mut lines, mut bytes, mut longest) = (0u64, 0, 0);
    let mut line = String::with_capacity(256);
    for _ in 0..times {
        let mut reader = BufReader::with_capacity(65536, File::open(path)?);
        while reader.read_line(&mut line)? > 0 {
            let length = line.strip_suffix('\n').map_or(line.len(), |held| held.strip_suffix('\r').unwrap_or(held).len());
            lines += 1;
            bytes += length;
            longest = longest.max(length);
            line.clear();
        }
    }
    println!("lines {lines}\nbytes {bytes}\nlongest {longest}");
    Ok(())
}

fn write_lines(count: u64, width: usize, out: &str) -> io::Result<()> {
    let text = letters(width);
    let mut writer = BufWriter::with_capacity(65536, File::create(out)?);
    for i in 0..count {
        writeln!(writer, "{i} {text} {}", i * 48271 % 1000003)?;
    }
    writer.flush()?;
    println!("lines {count}");
    Ok(())
}

fn filter(word: &str) -> io::Result<()> {
    let mut input = BufReader::with_capacity(65536, io::stdin().lock());
    let mut out = BufWriter::with_capacity(65536, io::stdout().lock());
    let mut line = String::with_capacity(256);
    while input.read_line(&mut line)? > 0 {
        let held = line.strip_suffix('\n').map_or(&line[..], |held| held.strip_suffix('\r').unwrap_or(held));
        if held.contains(word) {
            writeln!(out, "{held}")?;
        }
        line.clear();
    }
    out.flush()
}

fn random(path: &str, count: u64, size: usize, rising: bool) -> io::Result<()> {
    let file = File::open(path)?;
    let places = file.metadata()?.len() / size as u64;
    let mut buffer = vec![0; size];
    let (mut x, mut place) = (1u64, 0);
    let (mut bytes, mut sum) = (0, 0u64);
    for _ in 0..count {
        x = x * 48271 % 2147483647;
        place = if rising { place + 1 + x % 16 } else { x } % places;
        file.read_exact_at(&mut buffer, place * size as u64)?;
        bytes += buffer.len();
        sum += u64::from(buffer[0]) + u64::from(buffer[size - 1]);
    }
    println!("reads {count}\nbytes {bytes}\nsum {sum}");
    Ok(())
}

fn copy(folder: &str, out: &str) -> io::Result<()> {
    fs::create_dir_all(out)?;
    let paths = paths_of(folder)?;
    for (i, path) in paths.iter().enumerate() {
        fs::copy(path, Path::new(out).join(format!("{i}.txt")))?;
    }
    println!("files {}", paths.len());
    Ok(())
}

/// The names in a folder, and which are folders, in the order of the names, which `read_dir` does not promise.
fn listed(folder: &Path) -> io::Result<Vec<(OsString, bool)>> {
    let mut entries = fs::read_dir(folder)?
        .map(|entry| entry.and_then(|entry| Ok((entry.file_name(), entry.file_type()?.is_dir()))))
        .collect::<io::Result<Vec<_>>>()?;
    entries.sort_unstable();
    Ok(entries)
}

fn list(folder: &str, times: u64) -> io::Result<()> {
    let inside: Vec<PathBuf> = listed(Path::new(folder))?.into_iter().map(|(name, _)| Path::new(folder).join(name)).collect();
    let (mut names, mut bytes, mut folders) = (0u64, 0, 0u64);
    let mut ends = String::new();
    for _ in 0..times {
        for path in &inside {
            let entries = listed(path)?;
            for (name, is_folder) in &entries {
                names += 1;
                bytes += name.len();
                folders += u64::from(*is_folder);
            }
            if let (Some(first), Some(last)) = (entries.first(), entries.last()) {
                ends = format!("{} {}", first.0.display(), last.0.display());
            }
        }
    }
    println!("names {names}\nbytes {bytes}\nfolders {folders}\nthe last from and to {ends}");
    Ok(())
}

fn walk(folder: &str, times: u64) -> io::Result<()> {
    let (mut files, mut folders, mut bytes) = (0u64, 0u64, 0);
    for _ in 0..times {
        for entry in walkdir::WalkDir::new(folder).min_depth(1) {
            let entry = entry?;
            if entry.file_type().is_dir() {
                folders += 1;
            } else {
                files += 1;
                bytes += entry.metadata()?.len();
            }
        }
    }
    println!("files {files}\nfolders {folders}\nbytes {bytes}");
    Ok(())
}

fn info(folder: &str, times: u64) -> io::Result<()> {
    let paths = paths_of(folder)?;
    let (mut files, mut missing, mut bytes) = (0u64, 0u64, 0);
    for _ in 0..times {
        for path in &paths {
            match fs::metadata(path) {
                Ok(found) => {
                    files += 1;
                    bytes += found.len();
                }
                Err(cause) if cause.kind() == io::ErrorKind::NotFound => missing += 1,
                Err(cause) => return Err(cause),
            }
        }
    }
    println!("files {files}\nmissing {missing}\nbytes {bytes}");
    Ok(())
}

fn tree(count: u64, depth: u64, out: &str) -> io::Result<()> {
    for i in 0..count {
        let mut folder = Path::new(out).join(i.to_string());
        for level in 1..depth {
            folder.push(format!("d{level}"));
        }
        fs::create_dir_all(&folder)?;
        folder.push("file.txt");
        fs::write(&folder, "")?;
    }
    fs::remove_dir_all(out)?;
    println!("folders {}\nthere still {}", count * depth, Path::new(out).exists());
    Ok(())
}

fn save(count: u64, size: usize, out: &str) -> io::Result<()> {
    fs::create_dir_all(out)?;
    let text = letters(size + 26);
    let path = Path::new(out).join("settings.json");
    let fresh = Path::new(out).join("settings.json.new");
    for i in 0..count {
        let start = (i % 26) as usize;
        fs::write(&fresh, &text[start..start + size])?;
        fs::rename(&fresh, &path)?;
    }
    println!("saved {count}");
    Ok(())
}

fn root(folder: &str, times: u64) -> io::Result<()> {
    let names = names_of(folder)?;
    let inside = cap_std::fs::Dir::open_ambient_dir(Path::new(folder).join("files"), cap_std::ambient_authority())?;
    let (mut files, mut bytes) = (0u64, 0);
    for _ in 0..times {
        for name in &names {
            let text = inside.read_to_string(name)?;
            files += 1;
            bytes += text.len();
        }
    }
    println!("files {files}\nbytes {bytes}");
    Ok(())
}

fn together(folder: &str, tasks: usize, times: u64) -> io::Result<()> {
    let mut shares = vec![Vec::new(); tasks];
    let mut files = 0;
    for (i, path) in paths_of(folder)?.into_iter().enumerate() {
        shares[i % tasks].push(path);
        files += times;
    }
    let bytes = tokio::runtime::Builder::new_multi_thread().build()?.block_on(async {
        let reading: Vec<_> = shares
            .into_iter()
            .map(|share| {
                tokio::spawn(async move {
                    let mut bytes = 0;
                    for _ in 0..times {
                        for path in &share {
                            bytes += tokio::fs::read_to_string(path).await?.len();
                        }
                    }
                    io::Result::Ok(bytes)
                })
            })
            .collect();
        let mut bytes = 0;
        for part in reading {
            bytes += part.await??;
        }
        io::Result::Ok(bytes)
    })?;
    println!("files {files}\nbytes {bytes}");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // The number an argument is; one that is none, or is 0, fits no pattern below.
    let number = |place: usize| args.get(place).and_then(|word| word.parse::<u64>().ok()).filter(|value| *value > 0);
    let done = match (args.as_slice(), number(1), number(2), number(3)) {
        (["filter", word], ..) => filter(word),
        (["copy", folder, out], ..) => copy(folder, out),
        (["small", folder, _], _, Some(times), _) => small(folder, times),
        (["lines", path, _], _, Some(times), _) => lines(path, times),
        (["list", folder, _], _, Some(times), _) => list(folder, times),
        (["walk", folder, _], _, Some(times), _) => walk(folder, times),
        (["info", folder, _], _, Some(times), _) => info(folder, times),
        (["root", folder, _], _, Some(times), _) => root(folder, times),
        (["write", _, _, out], Some(count), Some(size), _) => write(count, size as usize, out),
        (["write-lines", _, _, out], Some(count), Some(width), _) => write_lines(count, width as usize, out),
        (["tree", _, _, out], Some(count), Some(depth), _) => tree(count, depth, out),
        (["save", _, _, out], Some(count), Some(size), _) => save(count, size as usize, out),
        (["async", folder, _, _], _, Some(tasks), Some(times)) => together(folder, tasks as usize, times),
        (["random", path, _, _, way @ ("any" | "rising")], _, Some(count), Some(size)) => random(path, count, size as usize, *way == "rising"),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Err(cause) = done {
        eprintln!("files: {cause}");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
