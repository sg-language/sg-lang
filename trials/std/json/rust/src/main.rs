//! `json` in Rust, on `serde_json` (choices 1553, 1629-1637, 4302). See ../sg/json.sg for the ways of using it
//! and what it prints.

use serde_json::Value;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::process::exit;

#[derive(Default)]
struct Counts {
    values: i64,
    nulls: i64,
    bools: i64,
    integers: i64,
    numbers: i64,
    strings: i64,
    arrays: i64,
    objects: i64,
    string_bytes: i64,
    name_bytes: i64,
    integer_sum: i64,
    number_bits: u64,
}

fn walk(value: &Value, c: &mut Counts) {
    c.values += 1;
    match value {
        Value::Null => c.nulls += 1,
        Value::Bool(_) => c.bools += 1,
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                c.integers += 1;
                c.integer_sum += i;
            } else {
                c.numbers += 1;
                c.number_bits = c.number_bits.wrapping_add(n.as_f64().unwrap().to_bits());
            }
        }
        Value::String(text) => {
            c.strings += 1;
            c.string_bytes += text.len() as i64;
        }
        Value::Array(items) => {
            c.arrays += 1;
            for item in items {
                walk(item, c);
            }
        }
        Value::Object(members) => {
            c.objects += 1;
            for (name, member) in members {
                c.name_bytes += name.len() as i64;
                walk(member, c);
            }
        }
    }
}

fn show(c: &Counts, out: &mut impl Write) -> io::Result<()> {
    writeln!(out, "values {}", c.values)?;
    writeln!(out, "null {}", c.nulls)?;
    writeln!(out, "bool {}", c.bools)?;
    writeln!(out, "integer {}", c.integers)?;
    writeln!(out, "number {}", c.numbers)?;
    writeln!(out, "string {}", c.strings)?;
    writeln!(out, "array {}", c.arrays)?;
    writeln!(out, "object {}", c.objects)?;
    writeln!(out, "string bytes {}", c.string_bytes)?;
    writeln!(out, "name bytes {}", c.name_bytes)?;
    writeln!(out, "integer sum {}", c.integer_sum)?;
    writeln!(out, "number bits {}", c.number_bits)
}

fn fail(message: String) -> ! {
    eprintln!("json: {message}");
    exit(1)
}

/// SplitMix64 over a place, so that the numbers are the same in every language.
fn mixed(place: u64) -> u64 {
    let mut z = place.wrapping_add(0x9E3779B97F4A7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
    z ^ (z >> 31)
}

const OBJECTS: usize = 1000;

fn get(members: usize, times: u64) {
    let words = ["id", "email", "status", "created", "quantity", "price", "country", "comment"];
    let names: Vec<String> = (0..members + members / 4).map(|i| format!("{}{i}", words[i % 8])).collect();
    let mut text = String::from("[");
    for j in 0..OBJECTS {
        text.push_str(if j == 0 { "{" } else { ",{" });
        for i in 0..members {
            write!(text, "{}\"{}\":{}", if i == 0 { "" } else { "," }, names[i], j * members + i).unwrap();
        }
        text.push('}');
    }
    text.push(']');
    let document: Value = serde_json::from_str(&text).unwrap();
    let objects = document.as_array().unwrap();
    let (mut found, mut missing, mut sum) = (0, 0, 0);
    for t in 0..times {
        let draw = mixed(t);
        let object = &objects[(draw >> 32) as usize % OBJECTS];
        match object.get(&names[(draw & 0xFFFFFFFF) as usize % names.len()]).and_then(Value::as_i64) {
            Some(value) => {
                found += 1;
                sum += value;
            }
            None => missing += 1,
        }
    }
    println!("found {found}\nmissing {missing}\nsum {sum}");
}

fn usage() -> ! {
    eprintln!("usage: json sum|copy|lines FILE | get MEMBERS TIMES");
    exit(2)
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 3 && args[0] == "get" {
        match (args[1].parse(), args[2].parse()) {
            (Ok(members), Ok(times)) if members > 0 => get(members, times),
            _ => usage(),
        }
        return Ok(());
    }
    if args.len() != 2 || !["sum", "copy", "lines"].contains(&args[0].as_str()) {
        usage();
    }
    let name = &args[1];
    let stdout = io::stdout();
    let mut out = io::BufWriter::with_capacity(65536, stdout.lock());
    let mut c = Counts::default();
    if args[0] == "lines" {
        let file = File::open(name).unwrap_or_else(|e| fail(format!("{name}: {e}")));
        let mut reader = BufReader::with_capacity(65536, file);
        let mut line = String::new();
        let mut number = 0u64;
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {}
                Err(e) => fail(format!("{name}: {e}")),
            }
            number += 1;
            match serde_json::from_str::<Value>(&line) {
                Ok(value) => walk(&value, &mut c),
                Err(e) => fail(format!("{name}, line {number}: {e}")),
            }
        }
        writeln!(out, "documents {number}")?;
        return show(&c, &mut out);
    }
    let text = std::fs::read_to_string(name).unwrap_or_else(|e| fail(format!("{name}: {e}")));
    let value: Value = serde_json::from_str(&text).unwrap_or_else(|e| fail(format!("{name}: {e}")));
    if args[0] == "sum" {
        walk(&value, &mut c);
        show(&c, &mut out)
    } else {
        serde_json::to_writer(&mut out, &value)?;
        writeln!(out)
    }
}
