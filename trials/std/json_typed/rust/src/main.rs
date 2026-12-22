// `json_typed` in Rust, on `serde_json` (choices 4042 to 4045, 4047). See ../sg/json_typed.sg for
// what it prints.

use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::process::exit;

const USAGE: &str = "usage: json_typed read FILE | write FILE TIMES | lines FILE | part FILE | stream FILE";

#[derive(Serialize, Deserialize)]
struct Address {
    street: String,
    city: String,
    zip: String,
    geo: Vec<f64>,
}

#[derive(Serialize, Deserialize)]
struct Event {
    at: i64,
    event: String,
    ok: bool,
}

#[derive(Serialize, Deserialize)]
struct Record {
    id: i64,
    name: String,
    email: String,
    active: bool,
    score: f64,
    balance: f64,
    tags: Vec<String>,
    address: Address,
    note: Option<String>,
    history: Vec<Event>,
}

/// A text lent from the input where it has no escape: `serde` lends through an `Option` only what
/// is a type of its own.
#[derive(Deserialize)]
struct Text<'a>(#[serde(borrow)] Cow<'a, str>);

#[derive(Deserialize)]
struct Part<'a> {
    id: i64,
    #[serde(borrow)]
    name: Text<'a>,
    #[serde(borrow)]
    email: Text<'a>,
    active: bool,
    score: f64,
    #[serde(borrow)]
    note: Option<Text<'a>>,
}

#[derive(Default)]
struct Counts {
    records: i64,
    bytes: usize,
    tags: usize,
    events: usize,
    whole: i64,
    sum: f64,
}

impl Counts {
    fn add(&mut self, r: &Record) {
        self.records += 1;
        self.bytes += r.name.len() + r.email.len() + r.note.as_ref().map_or(0, String::len);
        self.bytes += r.address.street.len() + r.address.city.len() + r.address.zip.len();
        self.tags += r.tags.len();
        self.bytes += r.tags.iter().map(String::len).sum::<usize>();
        self.events += r.history.len();
        for e in &r.history {
            self.bytes += e.event.len();
            self.whole += e.at % 1000 + e.ok as i64;
        }
        self.whole += r.id + r.active as i64;
        self.sum += r.score + r.balance;
        for g in &r.address.geo {
            self.sum += g;
        }
    }

    fn print(&self) {
        println!(
            "records {}\nbytes {}\ntags {}\nevents {}\nwhole {}\nsum {:.3}",
            self.records, self.bytes, self.tags, self.events, self.whole, self.sum
        );
    }
}

type Outcome = Result<(), Box<dyn Error>>;

fn read(path: &str) -> Outcome {
    let records: Vec<Record> = serde_json::from_slice(&fs::read(path)?)?;
    let mut counts = Counts::default();
    records.iter().for_each(|r| counts.add(r));
    counts.print();
    Ok(())
}

fn write(path: &str, times: usize) -> Outcome {
    let records: Vec<Record> = serde_json::from_slice(&fs::read(path)?)?;
    let (mut written, mut sum) = (0, 0u64);
    for _ in 0..times {
        let text = serde_json::to_string(&records)?;
        written += text.len();
        sum += text.as_bytes().iter().step_by(64).map(|b| *b as u64).sum::<u64>();
    }
    println!("bytes {written}\nsum {sum}");
    Ok(())
}

/// Each line of `path`, without its end.
fn each_line(path: &str, mut f: impl FnMut(&[u8]) -> Outcome) -> Outcome {
    let mut reader = BufReader::with_capacity(65536, File::open(path)?);
    let mut line = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        f(line.strip_suffix(b"\n").unwrap_or(&line))?;
    }
}

fn lines(path: &str) -> Outcome {
    let mut counts = Counts::default();
    each_line(path, |line| {
        counts.add(&serde_json::from_slice(line)?);
        Ok(())
    })?;
    counts.print();
    Ok(())
}

fn part(path: &str) -> Outcome {
    let mut counts = Counts::default();
    each_line(path, |line| {
        let p: Part = serde_json::from_slice(line)?;
        counts.records += 1;
        counts.bytes += p.name.0.len() + p.email.0.len() + p.note.map_or(0, |n| n.0.len());
        counts.whole += p.id + p.active as i64;
        counts.sum += p.score;
        Ok(())
    })?;
    counts.print();
    Ok(())
}

fn stream(path: &str) -> Outcome {
    let reader = BufReader::with_capacity(65536, File::open(path)?);
    let mut counts = Counts::default();
    for r in serde_json::Deserializer::from_reader(reader).into_iter::<Record>() {
        counts.add(&r?);
    }
    counts.print();
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match words[..] {
        ["read", path] => read(path),
        ["write", path, times] if times.parse::<usize>().is_ok() => write(path, times.parse().unwrap()),
        ["lines", path] => lines(path),
        ["part", path] => part(path),
        ["stream", path] => stream(path),
        _ => {
            eprintln!("{USAGE}");
            exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("json_typed: {}: {e}", args[1]);
        exit(1);
    }
}
