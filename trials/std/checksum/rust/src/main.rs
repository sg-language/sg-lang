//! `checksum` in Rust, on `crc32fast` and, for Adler-32, `adler2` or, built with the feature `simd-adler32`, the
//! crate of that name (choices 1553, 1629-1637, 1653, 1655, 4317). See ../../sg/checksum.sg for the ways of using it
//! and what it prints.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::process::exit;

#[cfg_attr(not(feature = "simd-adler32"), path = "with_adler2.rs")]
#[cfg_attr(feature = "simd-adler32", path = "with_simd.rs")]
mod adler;

const USAGE: &str = "usage: checksum crc32|adler32 FILE PIECE | lines FILE";

fn whole(path: &str, piece: usize, crc: bool) -> io::Result<()> {
    let mut source = File::open(path)?;
    let mut buffer = vec![0u8; 65536];
    let mut c = crc32fast::Hasher::new();
    let mut a = adler::Adler32::new();
    loop {
        let count = source.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        for part in buffer[..count].chunks(piece) {
            if crc {
                c.update(part);
            } else {
                adler::add(&mut a, part);
            }
        }
    }
    println!("{:08x}", if crc { c.finalize() } else { adler::value(&a) });
    Ok(())
}

fn lines(path: &str) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(65536, File::open(path)?);
    let mut line = Vec::new();
    let mut count = 0u64;
    let mut all = 0u32;
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            break;
        }
        if line.last() == Some(&b'\n') {
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
        }
        all ^= crc32fast::hash(&line);
        count += 1;
    }
    println!("lines {count}\nxor {all:08x}");
    Ok(())
}

fn wrong_use() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match words[..] {
        [kind @ ("crc32" | "adler32"), path, piece] => match piece.parse() {
            Err(_) | Ok(0) => wrong_use(),
            Ok(piece) => whole(path, piece, kind == "crc32"),
        },
        ["lines", path] => lines(path),
        _ => wrong_use(),
    };
    if let Err(e) = result {
        eprintln!("checksum: {}: {e}", args[1]);
        exit(1);
    }
}
