//! `encoding` in Rust, on `base64`, `hex` and `percent-encoding` (choices 1553, 1629-1637, 1659, 1660,
//! 4306). See ../../sg/encoding.sg for the ways of using it and what it prints.
//!
//! `base64` and `hex` are used the fastest way they offer, into buffers kept from one call to the next
//! (`encode_slice`, `decode_slice`, `encode_to_slice`, `decode_to_slice`), not a new `String` or
//! `Vec` for each; `percent` makes a new text each time, as Go's calls do.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, percent_decode_str, utf8_percent_encode};
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};
use std::process::exit;

const USAGE: &str = "usage: encoding encode FILE OUT | decode FILE OUT | encode-lines FILE OUT | decode-lines FILE OUT | hex COUNT SIZE | tokens COUNT LEAST MOST | percent COUNT plain|letters";
/// What RFC 3986 does not leave as it is.
const RESERVED: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'.').remove(b'_').remove(b'~');
const PLAIN: [&str; 8] = [
    "ada lovelace", "istanbul", "7f3a9c2e41", "40,50;60", "what is new?", "report-final_v2.pdf", "news/2026/12",
    "Please leave the parcel with the neighbour, thank you!",
];
const LETTERS: [&str; 8] = ["東京都渋谷区", "検索結果", "Москва", "новости", "Αθήνα", "서울특별시", "şığöüç", "北京市朝阳区建国路"];

struct SplitMix(u64);

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    /// `buffer` filled from as many values as it needs, each value's lowest byte first.
    fn fill(&mut self, buffer: &mut [u8]) {
        for chunk in buffer.chunks_mut(8) {
            let z = self.next().to_le_bytes();
            chunk.copy_from_slice(&z[..chunk.len()]);
        }
    }
}

fn last_eight(bytes: &[u8]) -> u64 {
    u64::from_le_bytes(bytes[bytes.len() - 8..].try_into().unwrap())
}

/// Fills `buffer` unless the end comes first; how many bytes.
fn read_full(source: &mut File, buffer: &mut [u8]) -> io::Result<usize> {
    let mut count = 0;
    while count < buffer.len() {
        match source.read(&mut buffer[count..]) {
            Ok(0) => break,
            Ok(n) => count += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(count)
}

fn encode(path: &str, out: &str) -> io::Result<()> {
    let mut source = File::open(path)?;
    let mut target = BufWriter::with_capacity(65536, File::create(out)?);
    let mut buffer = vec![0u8; 49152];
    let mut text = vec![0u8; 65536];
    let mut written = 0u64;
    loop {
        let count = read_full(&mut source, &mut buffer)?;
        if count == 0 {
            break;
        }
        let length = STANDARD.encode_slice(&buffer[..count], &mut text).unwrap();
        target.write_all(&text[..length])?;
        written += length as u64;
    }
    target.flush()?;
    println!("bytes {written}");
    Ok(())
}

fn decode(path: &str, out: &str) -> io::Result<()> {
    let mut source = File::open(path)?;
    let mut target = BufWriter::with_capacity(65536, File::create(out)?);
    let mut buffer = vec![0u8; 65536];
    let mut bytes = vec![0u8; 49152];
    let mut written = 0u64;
    loop {
        let count = read_full(&mut source, &mut buffer)?;
        if count == 0 {
            break;
        }
        match STANDARD.decode_slice(&buffer[..count], &mut bytes) {
            Ok(length) => {
                target.write_all(&bytes[..length])?;
                written += length as u64;
            }
            Err(e) => {
                eprintln!("encoding: {path}: not Base64: {e}");
                exit(1);
            }
        }
    }
    target.flush()?;
    println!("bytes {written}");
    Ok(())
}

fn encode_lines(path: &str, out: &str) -> io::Result<()> {
    let mut source = File::open(path)?;
    let mut target = BufWriter::with_capacity(65536, File::create(out)?);
    let mut buffer = vec![0u8; 49152];
    let mut text = vec![0u8; 1369];
    let mut written = 0u64;
    loop {
        let count = read_full(&mut source, &mut buffer)?;
        if count == 0 {
            break;
        }
        for piece in buffer[..count].chunks(1024) {
            let length = STANDARD.encode_slice(piece, &mut text).unwrap();
            text[length] = b'\n';
            target.write_all(&text[..length + 1])?;
            written += length as u64 + 1;
        }
    }
    target.flush()?;
    println!("bytes {written}");
    Ok(())
}

fn decode_lines(path: &str, out: &str) -> io::Result<()> {
    let mut source = BufReader::with_capacity(65536, File::open(path)?);
    let mut target = BufWriter::with_capacity(65536, File::create(out)?);
    let mut line = String::new();
    let mut bytes = Vec::with_capacity(1024);
    let mut written = 0u64;
    loop {
        line.clear();
        if source.read_line(&mut line)? == 0 {
            break;
        }
        bytes.clear();
        if let Err(e) = STANDARD.decode_vec(line.trim_end_matches('\n'), &mut bytes) {
            eprintln!("encoding: {path}: not Base64: {e}");
            exit(1);
        }
        target.write_all(&bytes)?;
        written += bytes.len() as u64;
    }
    target.flush()?;
    println!("bytes {written}");
    Ok(())
}

fn hex(count: u64, size: usize) {
    let mut random = SplitMix(1);
    let mut value = vec![0u8; size];
    let mut text = vec![0u8; size * 2];
    let mut back = vec![0u8; size];
    let (mut digits, mut sum, mut all) = (0u64, 0u64, 0u64);
    for i in 0..count {
        random.fill(&mut value);
        hex::encode_to_slice(&value, &mut text).unwrap();
        hex::decode_to_slice(&text, &mut back).expect("hex reads back");
        digits += text.len() as u64;
        sum += text[(i % text.len() as u64) as usize] as u64;
        all ^= last_eight(&back);
    }
    println!("values {count}\ndigits {digits}\nsum {sum}\nxor {all:016x}");
}

fn tokens(count: u64, least: usize, most: usize) {
    let mut random = SplitMix(1);
    let mut token = vec![0u8; most];
    let mut text = vec![0u8; most * 4 / 3 + 4];
    let mut back = vec![0u8; most];
    let (mut characters, mut sum, mut all) = (0u64, 0u64, 0u64);
    let lengths = (most - least + 1) as u64;
    for i in 0..count {
        let length = least + (random.next() % lengths) as usize;
        random.fill(&mut token[..length]);
        let written = URL_SAFE_NO_PAD.encode_slice(&token[..length], &mut text).unwrap();
        let read = URL_SAFE_NO_PAD.decode_slice(&text[..written], &mut back).expect("Base64 reads back");
        characters += written as u64;
        sum += text[(i % written as u64) as usize] as u64;
        all ^= last_eight(&back[..read]);
    }
    println!("tokens {count}\ncharacters {characters}\nsum {sum}\nxor {all:016x}");
}

fn percent(count: u64, values: [&str; 8]) {
    let (mut characters, mut bytes, mut sum) = (0usize, 0usize, 0u64);
    for i in 0..count as usize {
        let text = utf8_percent_encode(values[i % 8], RESERVED).to_string();
        characters += text.len();
        sum += text.as_bytes()[i % text.len()] as u64;
        let back = percent_decode_str(&text).decode_utf8().expect("the value was text");
        bytes += back.len();
        sum += back.as_bytes()[i % back.len()] as u64;
    }
    println!("values {count}\ncharacters {characters}\nbytes {bytes}\nsum {sum}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let number = |word: &str| word.parse::<i64>().ok().filter(|n| *n >= 0).map(|n| n as u64);
    let result = match words[..] {
        ["encode", path, out] => encode(path, out),
        ["decode", path, out] => decode(path, out),
        ["encode-lines", path, out] => encode_lines(path, out),
        ["decode-lines", path, out] => decode_lines(path, out),
        _ => {
            // A value of less than 8 bytes has no last 8.
            match (words.first(), words.get(1).and_then(|w| number(w)), &words[words.len().min(2)..]) {
                (Some(&"hex"), Some(count), [size]) if number(size) >= Some(8) => hex(count, number(size).unwrap() as usize),
                (Some(&"tokens"), Some(count), [least, most]) if number(least) >= Some(8) && number(most) >= number(least) => {
                    tokens(count, number(least).unwrap() as usize, number(most).unwrap() as usize)
                }
                (Some(&"percent"), Some(count), ["plain"]) => percent(count, PLAIN),
                (Some(&"percent"), Some(count), ["letters"]) => percent(count, LETTERS),
                _ => {
                    eprintln!("{USAGE}");
                    exit(2);
                }
            }
            return;
        }
    };
    if let Err(e) = result {
        eprintln!("encoding: {}: {e}", args[1]);
        exit(1);
    }
}
