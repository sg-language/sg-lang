//! `streams`: the contracts of a stream of bytes of SG, `IReader` and `IWriter`, measured against
//! Rust's `dyn Read` and `dyn Write`. Four ways of using them:
//!
//!     streams copy IN OUT     IN copied to OUT through the traits, 64 KB at a time
//!     streams small IN OUT    the same, 16 bytes at a time: a call through the trait for each
//!     streams wrap IN OUT     IN through a reader that wraps any reader and gives small letters
//!                             as capitals, 4 KB at a time
//!     streams memory IN       IN read whole, then read from a reader of the program over those
//!                             bytes into a writer of the program that adds them up, 64 bytes at
//!                             a time: nothing of the system between the calls
//!
//! Each prints how many bytes went through; `memory` their sum too. A file that cannot be read or
//! written is told on the standard error, with exit code 1; a wrong use, with 2.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::process::ExitCode;

/// Gives the small letters of any reader as capitals.
struct Capitals {
    inner: Box<dyn Read>,
}

impl Read for Capitals {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let got = self.inner.read(buffer)?;
        for b in &mut buffer[..got] {
            if (97..=122).contains(b) {
                *b -= 32;
            }
        }
        Ok(got)
    }
}

/// A reader over bytes in memory.
struct Memory {
    held: Vec<u8>,
    at: usize,
}

impl Read for Memory {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let count = (self.held.len() - self.at).min(buffer.len());
        buffer[..count].copy_from_slice(&self.held[self.at..self.at + count]);
        self.at += count;
        Ok(count)
    }
}

/// A writer that adds up what it is given.
struct Sum {
    count: u64,
    sum: u64,
}

impl Write for Sum {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        for b in bytes {
            self.sum += u64::from(*b);
        }
        self.count += bytes.len() as u64;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Written once for every reader and every writer.
fn copy(source: &mut dyn Read, target: &mut dyn Write, size: usize) -> io::Result<u64> {
    let mut buffer = vec![0u8; size];
    let mut total = 0;
    loop {
        let got = source.read(&mut buffer)?;
        if got == 0 {
            target.flush()?;
            return Ok(total);
        }
        target.write_all(&buffer[..got])?;
        total += got as u64;
    }
}

fn files(mode: &str, input: &str, output: &str) -> io::Result<()> {
    let mut target: Box<dyn Write> = Box::new(BufWriter::new(File::create(output)?));
    let total = if mode == "wrap" {
        let mut source: Box<dyn Read> = Box::new(Capitals { inner: Box::new(BufReader::new(File::open(input)?)) });
        copy(&mut *source, &mut *target, 4096)?
    } else {
        let mut source: Box<dyn Read> = Box::new(BufReader::new(File::open(input)?));
        copy(&mut *source, &mut *target, if mode == "small" { 16 } else { 65536 })?
    };
    drop(target);
    println!("{total}");
    Ok(())
}

fn memory(input: &str) -> io::Result<()> {
    let mut source: Box<dyn Read> = Box::new(Memory { held: std::fs::read(input)?, at: 0 });
    let mut sum = Sum { count: 0, sum: 0 };
    copy(&mut *source, &mut sum, 64)?;
    println!("{} {}", sum.count, sum.sum);
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let known = (args.len() == 4 && matches!(args[1].as_str(), "copy" | "small" | "wrap")) || (args.len() == 3 && args[1] == "memory");
    if !known {
        eprintln!("usage: streams copy IN OUT | small IN OUT | wrap IN OUT | memory IN");
        return ExitCode::from(2);
    }
    let result = if args[1] == "memory" { memory(&args[2]) } else { files(&args[1], &args[2], &args[3]) };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(cause) => {
            eprintln!("streams: {cause}");
            ExitCode::from(1)
        }
    }
}
