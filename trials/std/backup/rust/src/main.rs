//! `backup` in Rust, on `flate2`, `sha2`, `crc32fast` and `tracing` (choice 4320). See ../../sg/backup.sg for what it does
//! and prints. What writes the lines of the log is in with_subscriber.rs, and with the feature `fast`, which puts `zlib-rs`
//! behind `flate2` too, in with_appender.rs.

use flate2::Compression;
use flate2::bufread::MultiGzDecoder;
use flate2::write::GzEncoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::Path;
use std::process::ExitCode;
use tracing::{info, warn};

#[cfg_attr(feature = "fast", path = "with_appender.rs")]
#[cfg_attr(not(feature = "fast"), path = "with_subscriber.rs")]
mod log;

const PIECE: usize = 65536;
const USAGE: &str = "usage: backup make FILE SIZE FOLDER | backup check FOLDER";

/// What is known of a part before it is compressed.
#[derive(Serialize, Deserialize, PartialEq)]
struct Part {
    bytes: u64,
    crc32: String,
    sha256: String,
}

#[derive(Serialize, Deserialize, Default)]
struct Manifest {
    bytes: u64,
    parts: Vec<Part>,
}

/// What is added up of the bytes of a part.
#[derive(Default)]
struct Sums {
    bytes: u64,
    crc32: crc32fast::Hasher,
    sha256: Sha256,
}

impl Sums {
    fn add(&mut self, piece: &[u8]) {
        self.bytes += piece.len() as u64;
        self.crc32.update(piece);
        self.sha256.update(piece);
    }

    fn part(self) -> Part {
        Part { bytes: self.bytes, crc32: format!("{:08x}", self.crc32.finalize()), sha256: hex::encode(self.sha256.finalize()) }
    }
}

/// A writer that adds up what it is given and hands it on to another one.
struct Summed<W> {
    sums: Sums,
    inner: W,
}

impl<W: Write> Write for Summed<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let count = self.inner.write(bytes)?;
        self.sums.add(&bytes[..count]);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

/// All of any reader into any writer, a piece at a time.
fn copy(source: &mut impl Read, target: &mut impl Write, buffer: &mut [u8]) -> io::Result<()> {
    loop {
        let count = source.read(buffer)?;
        if count == 0 {
            return Ok(());
        }
        target.write_all(&buffer[..count])?;
    }
}

fn name_of(number: usize) -> String {
    format!("part-{number:05}.gz")
}

fn make(path: &str, size: u64, folder: &Path) -> io::Result<()> {
    let source = File::open(path)?;
    let length = source.metadata()?.len();
    fs::create_dir_all(folder)?;
    let mut buffer = vec![0; PIECE];
    let mut manifest = Manifest::default();
    for number in 0..length.div_ceil(size) as usize {
        let file = BufWriter::with_capacity(PIECE, File::create(folder.join(name_of(number)))?);
        let mut target = Summed { sums: Sums::default(), inner: GzEncoder::new(file, Compression::new(6)) };
        copy(&mut (&source).take(size), &mut target, &mut buffer)?;
        target.inner.finish()?.flush()?;
        let part = target.sums.part();
        info!(part = number, bytes = part.bytes, crc32 = part.crc32, sha256 = part.sha256, "part written");
        manifest.bytes += part.bytes;
        manifest.parts.push(part);
    }
    fs::write(folder.join("manifest.json"), serde_json::to_vec(&manifest)?)
}

/// What a part holds, opened no further than a byte past the `bytes` it should have.
fn opened(path: &Path, bytes: u64, buffer: &mut [u8]) -> io::Result<Part> {
    let reader = MultiGzDecoder::new(BufReader::with_capacity(PIECE, File::open(path)?));
    let mut target = Summed { sums: Sums::default(), inner: io::sink() };
    copy(&mut reader.take(bytes.saturating_add(1)), &mut target, buffer)?;
    Ok(target.sums.part())
}

/// Whether every part is what the manifest says.
fn check(folder: &Path) -> io::Result<bool> {
    let text = fs::read(folder.join("manifest.json"))?;
    let manifest: Manifest = serde_json::from_slice(&text)?;
    let mut buffer = vec![0; PIECE];
    let (mut damaged, mut whole) = (0, 0);
    for (number, part) in manifest.parts.iter().enumerate() {
        let why = match opened(&folder.join(name_of(number)), part.bytes, &mut buffer) {
            Ok(found) if found == *part => {
                whole += part.bytes;
                continue;
            }
            Ok(_) => "it holds something else".to_string(),
            Err(cause) => cause.to_string(),
        };
        damaged += 1;
        println!("damaged {}", name_of(number));
        warn!(part = number, why, "part damaged");
    }
    let sum = hex::encode(Sha256::digest(&text));
    println!("parts {}\ndamaged {damaged}\nbytes {whole}\nmanifest {sum}", manifest.parts.len());
    Ok(damaged == 0)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (size, folder) = match words[..] {
        ["make", _, size, folder] => (size.parse().ok().filter(|&size: &u64| size > 0), folder),
        ["check", folder] => (Some(0), folder),
        _ => (None, ""),
    };
    let Some(size) = size else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    // What writes the lines is held until the end of `main`, where the last of them is written.
    let _end = log::json();
    let folder = Path::new(folder);
    let made = if size > 0 { make(words[1], size, folder) } else { Ok(()) };
    match made.and_then(|()| check(folder)) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(cause) => {
            eprintln!("backup: {}: {cause}", words[1]);
            ExitCode::FAILURE
        }
    }
}
