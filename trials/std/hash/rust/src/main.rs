//! `hash` in Rust, on `sha2` and `hmac` (choices 1553, 1629-1637, 1653-1654, 4317). See ../../sg/hash.sg for the
//! ways of using it and what it prints.

use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256, Sha384, Sha512};
use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::process::exit;

const USAGE: &str = "usage: hash sha256|sha384|sha512 FILE PIECE | chain COUNT 32|64 | hmac FILE";

fn hex(bytes: &[u8]) -> String {
    let mut text = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        write!(text, "{b:02x}").unwrap();
    }
    text
}

fn whole<D: Digest>(path: &str, piece: usize) -> io::Result<()> {
    let mut source = File::open(path)?;
    let mut buffer = vec![0u8; 65536];
    let mut h = D::new();
    loop {
        let count = source.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        for part in buffer[..count].chunks(piece) {
            h.update(part);
        }
    }
    println!("{}", hex(&h.finalize()));
    Ok(())
}

fn chain(count: u64) {
    let mut h = [0u8; 32];
    for _ in 0..count {
        h = Sha256::digest(h).into();
    }
    println!("{}", hex(&h));
}

fn nodes(count: u64) {
    let mut pair = [0u8; 64];
    let mut h = [0u8; 32];
    let mut side = 0;
    for _ in 0..count {
        h = Sha256::digest(pair).into();
        pair[side..side + 32].copy_from_slice(&h);
        side = 32 - side;
    }
    println!("{}", hex(&h));
}

fn hmac(path: &str) -> io::Result<()> {
    let key: Vec<u8> = (0..32).collect();
    let mut reader = BufReader::with_capacity(65536, File::open(path)?);
    let mut line = Vec::new();
    let mut lines = 0u64;
    let mut all = [0u8; 32];
    // Kept, and a copy of it taken for each line, as a program that signs many texts under one key does: the key is
    // taken in once.
    let keyed = Hmac::<Sha256>::new_from_slice(&key).expect("any length of key");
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
        let mut mac = keyed.clone();
        mac.update(&line);
        let tag = mac.finalize().into_bytes();
        for (a, t) in all.iter_mut().zip(tag.iter()) {
            *a ^= t;
        }
        lines += 1;
    }
    println!("lines {lines}\nxor {}", hex(&all));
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
        ["chain", count, size] => match (count.parse(), size) {
            (Ok(count), "32") => return chain(count),
            (Ok(count), "64") => return nodes(count),
            _ => wrong_use(),
        },
        [kind @ ("sha256" | "sha384" | "sha512"), path, piece] => match (kind, piece.parse()) {
            (_, Err(_) | Ok(0)) => wrong_use(),
            ("sha256", Ok(piece)) => whole::<Sha256>(path, piece),
            ("sha384", Ok(piece)) => whole::<Sha384>(path, piece),
            (_, Ok(piece)) => whole::<Sha512>(path, piece),
        },
        ["hmac", path] => hmac(path),
        _ => wrong_use(),
    };
    if let Err(e) = result {
        eprintln!("hash: {}: {e}", args[1]);
        exit(1);
    }
}
