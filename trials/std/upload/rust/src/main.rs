//! `upload` in Rust, on `zip`, `flate2`, `sha2`, `hmac`, `rand` and `tracing` (choice 4320). See ../../sg/upload.sg for what
//! it does and prints. What writes the lines of the log and draws a token is in with_plain.rs, and with the feature
//! `fast`, which puts `zlib-rs` behind `flate2` too, in with_fast.rs.

use flate2::Compression;
use flate2::write::GzEncoder;
use hmac::{Hmac, KeyInit, Mac};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::borrow::Cow;
use std::fs;
use std::io::{self, Cursor, ErrorKind, Read, Write};
use std::path::Path;
use std::process::exit;
use tracing::info;
use zip::ZipArchive;

#[cfg_attr(feature = "fast", path = "with_fast.rs")]
#[cfg_attr(not(feature = "fast"), path = "with_plain.rs")]
mod way;

const MOST_ENTRIES: usize = 1000;
const MOST_UNPACKED: u64 = 50_000_000;
const TEXT: &str = "word/document.xml";

struct Request {
    signature: String,
    /// The place of its body in the list of them.
    body: usize,
}

struct Inbox {
    key: Vec<u8>,
    requests: Vec<Request>,
    bodies: Vec<Vec<u8>>,
}

/// Why an upload is refused.
struct Refusal {
    status: u16,
    why: &'static str,
}

const NOT_SIGNED: Refusal = Refusal { status: 401, why: "the signature is not that of the body" };
const NOT_WHOLE: Refusal = Refusal { status: 400, why: "the body is not a whole archive" };
const LEADS_OUT: Refusal = Refusal { status: 400, why: "a name in the archive leads out of it" };
const TOO_MANY: Refusal = Refusal { status: 413, why: "the archive has too many entries" };
const TOO_LARGE: Refusal = Refusal { status: 413, why: "the archive opens into too much" };
const NO_TEXT: Refusal = Refusal { status: 422, why: "the archive has no text" };
const NOT_TEXT: Refusal = Refusal { status: 400, why: "the text is not one" };

/// An archive that holds to the rules, the size of each of its entries, and its text.
struct Document<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
    sizes: Vec<u64>,
    text: String,
}

/// The names of what is answered are lent from the archive.
#[derive(Serialize)]
struct Entry<'a> {
    name: Cow<'a, str>,
    size: u64,
}

#[derive(Serialize)]
struct Kept<'a> {
    name: &'a str,
    link: String,
    bytes: usize,
    text: usize,
    entries: Vec<Entry<'a>>,
}

#[derive(Serialize)]
struct Problem {
    status: u16,
    error: &'static str,
}

struct Answer {
    status: u16,
    entries: usize,
    text: usize,
    id: u64,
    packed: Vec<u8>,
}

/// Whether the signature is that of the body. The key is taken in once, and what came of it copied for each body.
fn is_signed(keyed: &Hmac<Sha256>, signature: &str, body: &[u8]) -> bool {
    let Some(Ok(sent)) = signature.strip_prefix("sha256=").map(hex::decode) else {
        return false;
    };
    let mut mac = keyed.clone();
    mac.update(body);
    // It compares in a time that tells nothing.
    mac.verify_slice(&sent).is_ok()
}

/// The document a body is, or why it is none.
fn document_of(body: &[u8]) -> Result<Document<'_>, Refusal> {
    let mut archive = ZipArchive::new(Cursor::new(body)).map_err(|_| NOT_WHOLE)?;
    if archive.len() > MOST_ENTRIES {
        return Err(TOO_MANY);
    }
    let mut sizes = Vec::with_capacity(archive.len());
    let mut unpacked = 0u64;
    for i in 0..archive.len() {
        let entry = archive.by_index_data(i).map_err(|_| NOT_WHOLE)?;
        // The crate lets such a name through, and has this call to look at it.
        if entry.enclosed_name().is_none() {
            return Err(LEADS_OUT);
        }
        unpacked = unpacked.saturating_add(entry.size());
        sizes.push(entry.size());
    }
    if unpacked > MOST_UNPACKED {
        return Err(TOO_LARGE);
    }
    let at = archive.index_for_name(TEXT).ok_or(NO_TEXT)?;
    let size = sizes[at];
    let mut text = Vec::with_capacity(size as usize);
    // A byte past its size is as far as it is opened.
    let read = archive.by_index(at).map_err(io::Error::other).and_then(|entry| entry.take(size + 1).read_to_end(&mut text));
    if read.map_or(true, |read| read as u64 != size) {
        return Err(NOT_WHOLE);
    }
    let text = String::from_utf8(text).map_err(|_| NOT_TEXT)?;
    Ok(Document { archive, sizes, text })
}

fn packed(value: &impl Serialize) -> Vec<u8> {
    let text = serde_json::to_vec(value).expect("an answer is JSON");
    let mut encoder = GzEncoder::new(Vec::new(), Compression::new(6));
    encoder.write_all(&text).and_then(|()| encoder.finish()).expect("memory can be written")
}

/// A line of the log for each upload, kept or refused.
fn told(upload: u64, status: u16, why: &str, bytes: usize, entries: usize, sha256: &str) {
    info!(upload, status, why, bytes, entries, sha256, "upload answered");
}

fn refused(upload: u64, Refusal { status, why }: Refusal, bytes: usize, name: &str) -> Answer {
    told(upload, status, why, bytes, 0, name);
    Answer { status, entries: 0, text: 0, id: 0, packed: packed(&Problem { status, error: why }) }
}

fn answered(keyed: &Hmac<Sha256>, signature: &str, body: &[u8], upload: u64) -> Answer {
    if !is_signed(keyed, signature, body) {
        return refused(upload, NOT_SIGNED, body.len(), "");
    }
    let hash = Sha256::digest(body);
    let name = hex::encode(hash);
    let document = match document_of(body) {
        Ok(document) => document,
        Err(why) => return refused(upload, why, body.len(), &name),
    };
    let names = document.archive.file_names().map(|name| name.unwrap_or_default());
    let entries: Vec<Entry> = names.zip(&document.sizes).map(|(name, &size)| Entry { name, size }).collect();
    let (count, text) = (entries.len(), document.text.len());
    let mut token = [0; 32];
    way::fill(&mut token);
    told(upload, 201, "kept", body.len(), count, &name);
    let link = format!("https://files.example.com/d/{}", hex::encode(token));
    let id = u64::from_be_bytes(hash[..8].try_into().expect("eight bytes"));
    Answer { status: 201, entries: count, text, id, packed: packed(&Kept { name: &name, link, bytes: body.len(), text, entries }) }
}

fn inbox_of(folder: &Path) -> io::Result<Inbox> {
    let mut names = Vec::new();
    let mut inbox = Inbox { key: fs::read(folder.join("key"))?, requests: Vec::new(), bodies: Vec::new() };
    let list = fs::read_to_string(folder.join("requests.txt"))?;
    for line in list.lines() {
        let (signature, name) = line.split_once(' ').ok_or(ErrorKind::InvalidData)?;
        let body = names.iter().position(|known| *known == name).unwrap_or(names.len());
        if body == names.len() {
            names.push(name);
            inbox.bodies.push(fs::read(folder.join(name))?);
        }
        inbox.requests.push(Request { signature: signature.to_string(), body });
    }
    if inbox.requests.is_empty() { Err(ErrorKind::InvalidData.into()) } else { Ok(inbox) }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (count, folder) = match words[..] {
        [count, folder] => (count.parse::<u64>().ok(), folder),
        _ => (None, ""),
    };
    let Some(count) = count else {
        eprintln!("usage: upload COUNT FOLDER");
        exit(2);
    };
    let inbox = inbox_of(Path::new(folder)).unwrap_or_else(|cause| {
        eprintln!("upload: {folder}: {cause}");
        exit(1);
    });
    let keyed = Hmac::<Sha256>::new_from_slice(&inbox.key).expect("any length of key");
    // What writes the lines is held until the end of `main`, where the last of them is written.
    let _end = way::json();
    let statuses = [201, 400, 401, 413, 422];
    let mut answers = [0; 5];
    let (mut entries, mut text, mut ids, mut bytes) = (0, 0, 0u64, 0u64);
    for upload in 0..count {
        let request = &inbox.requests[(upload % inbox.requests.len() as u64) as usize];
        // Received: a body is bytes of its own, as a server reads it from a connection.
        let body = inbox.bodies[request.body].clone();
        let answer = answered(&keyed, &request.signature, &body, upload);
        answers[statuses.iter().position(|s| *s == answer.status).expect("a status is one of five")] += 1;
        entries += answer.entries;
        text += answer.text;
        ids = ids.wrapping_add(answer.id);
        let end = answer.packed.last_chunk().expect("a gzip ends with its length");
        bytes += u32::from_le_bytes(*end) as u64;
    }
    for (status, answers) in statuses.iter().zip(answers) {
        println!("{status} {answers}");
    }
    println!("entries {entries}\ntext {text}\nnames {ids:016x}\nanswers {bytes}");
}
