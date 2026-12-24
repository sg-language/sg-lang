//! `streams` in Rust, on `dyn Read` and `dyn Write` of its library and on `tokio`'s `AsyncRead` and
//! `AsyncWrite` (choice 4318). See ../sg/streams.sg for the ways of using it and what it prints.

use std::fs::File;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::pin::Pin;
use std::process::ExitCode;
use std::task::{Context, Poll};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadBuf};

const USAGE: &str = "usage: streams copy IN PIECE OUT | wrap IN DEPTH OUT | memory IN PIECE | async IN PIECE";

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

impl AsyncRead for Memory {
    fn poll_read(mut self: Pin<&mut Self>, _: &mut Context<'_>, buffer: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let count = (self.held.len() - self.at).min(buffer.remaining());
        buffer.put_slice(&self.held[self.at..self.at + count]);
        self.at += count;
        Poll::Ready(Ok(()))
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

impl AsyncWrite for Sum {
    fn poll_write(mut self: Pin<&mut Self>, _: &mut Context<'_>, bytes: &[u8]) -> Poll<io::Result<usize>> {
        Poll::Ready(Write::write(&mut *self, bytes))
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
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

/// The same, awaited.
async fn copy_async(source: &mut (dyn AsyncRead + Unpin), target: &mut (dyn AsyncWrite + Unpin), size: usize) -> io::Result<u64> {
    let mut buffer = vec![0u8; size];
    let mut total = 0;
    loop {
        let got = source.read(&mut buffer).await?;
        if got == 0 {
            target.flush().await?;
            return Ok(total);
        }
        target.write_all(&buffer[..got]).await?;
        total += got as u64;
    }
}

/// The files have 64 KB before them, which is what SG's have by themselves.
fn files(input: &str, output: &str, depth: usize, piece: usize) -> io::Result<()> {
    let mut target: Box<dyn Write> = Box::new(BufWriter::with_capacity(65536, File::create(output)?));
    let mut source: Box<dyn Read> = Box::new(BufReader::with_capacity(65536, File::open(input)?));
    for _ in 0..depth {
        source = Box::new(Capitals { inner: source });
    }
    let total = copy(&mut *source, &mut *target, piece)?;
    drop(target);
    println!("{total}");
    Ok(())
}

fn memory(input: &str, piece: usize) -> io::Result<()> {
    let mut source: Box<dyn Read> = Box::new(Memory { held: std::fs::read(input)?, at: 0 });
    let mut sum = Sum { count: 0, sum: 0 };
    copy(&mut *source, &mut sum, piece)?;
    println!("{} {}", sum.count, sum.sum);
    Ok(())
}

async fn memory_async(held: Vec<u8>, piece: usize) -> io::Result<()> {
    let mut source: Box<dyn AsyncRead + Unpin> = Box::new(Memory { held, at: 0 });
    let mut sum = Sum { count: 0, sum: 0 };
    copy_async(&mut *source, &mut sum, piece).await?;
    println!("{} {}", sum.count, sum.sum);
    sum.shutdown().await
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let known = match args.first().map(String::as_str) {
        Some("copy" | "wrap") => args.len() == 4,
        Some("memory" | "async") => args.len() == 3,
        _ => false,
    };
    let number = if known { args[2].parse::<i32>().unwrap_or(0) } else { 0 };
    if number < 1 {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let number = number as usize;
    let result = match args[0].as_str() {
        "copy" => files(&args[1], &args[3], 0, number),
        "wrap" => files(&args[1], &args[3], number, 4096),
        "memory" => memory(&args[1], number),
        // The runtime `#[tokio::main]` makes, for the one way that needs one.
        _ => std::fs::read(&args[1])
            .and_then(|held| tokio::runtime::Runtime::new()?.block_on(memory_async(held, number))),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(cause) => {
            eprintln!("streams: {cause}");
            ExitCode::from(1)
        }
    }
}
