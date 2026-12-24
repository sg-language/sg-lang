// `time` in Rust, on `chrono`, `httpdate` and the clocks of the standard library (choices 1553, 1629-1637, 1667,
// 1668, 4307). See ../sg/time.sg for what it does and prints.
//
// `format` writes with `to_rfc3339_opts(SecondsFormat::AutoSi, true)`, the way `chrono` offers
// for this form, whose fraction has 3, 6 or 9 digits as SG's; it is four times as fast as
// `write!` with `format("%Y-%m-%dT%H:%M:%S%.fZ")` into the kept text.

use chrono::{DateTime, Datelike, Local, SecondsFormat, Timelike, Utc};
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process::exit;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const USAGE: &str = "usage: time format COUNT mixed|whole | parse FILE | local COUNT far|near | clock COUNT steady|wall
       | http-date COUNT good|mixed";

struct SplitMix(u64);

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    /// The start of a second from `low` up to `high`.
    fn second_of(&mut self, low: i64, high: i64) -> i64 {
        low + (self.next() % (high - low) as u64) as i64
    }

    /// A part of a second in as many units: never one that ends in a zero, which a form of Go's leaves out.
    fn part(&mut self, units: u64) -> u32 {
        let count = (self.next() % units) as u32;
        if count % 10 == 0 { count + 1 } else { count }
    }
}

/// The first seconds of 1900, 2000, 2020, 2030 and 2200, since 1970.
const OF_1900: i64 = -2208988800;
const OF_2000: i64 = 946684800;
const OF_2020: i64 = 1577836800;
const OF_2030: i64 = 1893456000;
const OF_2200: i64 = 7258118400;

/// A moment from `low` up to `high`: whole seconds, or a fraction of milliseconds, microseconds or
/// nanoseconds, each as likely.
fn moment(random: &mut SplitMix, low: i64, high: i64) -> DateTime<Utc> {
    let seconds = random.second_of(low, high);
    let nanoseconds = match random.next() % 4 {
        1 => random.part(1000) * 1_000_000,
        2 => random.part(1_000_000) * 1000,
        3 => random.part(1_000_000_000),
        _ => 0,
    };
    DateTime::from_timestamp(seconds, nanoseconds).unwrap()
}

fn format(count: u64, whole: bool) {
    let mut random = SplitMix(1);
    let mut text = String::with_capacity(64);
    let (mut characters, mut sum) = (0u64, 0u64);
    for i in 0..count {
        let t = if whole {
            DateTime::from_timestamp(random.second_of(OF_1900, OF_2200), 0).unwrap()
        } else {
            moment(&mut random, OF_1900, OF_2200)
        };
        text.clear();
        text.push_str(&t.to_rfc3339_opts(SecondsFormat::AutoSi, true));
        characters += text.len() as u64;
        sum += text.as_bytes()[(i % text.len() as u64) as usize] as u64;
    }
    println!("moments {count}\ncharacters {characters}\nsum {sum}");
}

fn parse(path: &str) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(65536, File::open(path)?);
    let mut line = String::new();
    let (mut count, mut seconds, mut nanoseconds, mut offsets) = (0i64, 0i64, 0i64, 0i64);
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        count += 1;
        let text = line.strip_suffix('\n').unwrap_or(&line);
        let text = text.strip_suffix('\r').unwrap_or(text);
        match DateTime::parse_from_rfc3339(text) {
            Ok(seen) => {
                seconds += seen.timestamp();
                nanoseconds += seen.timestamp_subsec_nanos() as i64;
                offsets += seen.offset().local_minus_utc() as i64;
            }
            Err(e) => {
                eprintln!("time: {path}: line {count}: not a moment: {e}");
                exit(1);
            }
        }
    }
    println!("lines {count}\nseconds {seconds}\nnanoseconds {nanoseconds}\noffsets {offsets}");
    Ok(())
}

fn local(count: u64, near: bool) {
    let mut random = SplitMix(1);
    let (low, high) = if near { (OF_2020, OF_2030) } else { (OF_1900, OF_2200) };
    let (mut offsets, mut parts) = (0i64, 0i64);
    for _ in 0..count {
        let seen = moment(&mut random, low, high).with_timezone(&Local);
        offsets += seen.offset().local_minus_utc() as i64;
        parts += (seen.year() + seen.month() as i32 + seen.day() as i32 + seen.hour() as i32 + seen.minute() as i32) as i64;
    }
    println!("moments {count}\noffsets {offsets}\nparts {parts}");
}

fn steady(count: u64) {
    let mut last = Instant::now();
    let mut forward = true;
    for _ in 0..count {
        let now = Instant::now();
        if now < last {
            forward = false;
        }
        last = now;
    }
    println!("reads {count}\nforward {forward}");
}

fn wall(count: u64) {
    let first = SystemTime::now();
    let (before, after) = (first - Duration::from_secs(60), first + Duration::from_secs(60));
    let mut near = true;
    for _ in 0..count {
        let now = SystemTime::now();
        if now < before || now > after {
            near = false;
        }
    }
    println!("reads {count}\nnear {near}");
}

/// The date of HTTP of a moment as another may send it, the one at `index`: as it is, in one of the two older
/// forms, or as something that is no date.
fn sent(made: SystemTime, index: usize) -> String {
    let seen = DateTime::<Utc>::from(made);
    match index % 16 {
        3 => "0".to_string(),
        7 => "-1".to_string(),
        11 => "2026-12-24T09:41:30Z".to_string(),
        15 => seen.format("%a, %d %b %Y %H:%M:%S +0000").to_string(),
        5 => seen.format("%A, %d-%b-%y %H:%M:%S GMT").to_string(),
        13 => seen.format("%a %b %e %H:%M:%S %Y").to_string(),
        _ => httpdate::fmt_http_date(made),
    }
}

fn http_date(count: usize, mixed: bool) {
    let mut random = SplitMix(1);
    let moments: Vec<SystemTime> =
        (0..1024).map(|_| UNIX_EPOCH + Duration::from_secs(random.second_of(OF_2000, OF_2030) as u64)).collect();
    let texts: Vec<String> = moments.iter().enumerate().map(|(i, made)| sent(*made, i)).collect();
    let since = |seen: SystemTime| seen.duration_since(UNIX_EPOCH).unwrap().as_secs();
    let (mut refused, mut seconds, mut characters, mut sum) = (0u64, 0u64, 0usize, 0u64);
    for i in 0..count {
        if mixed {
            match httpdate::parse_http_date(&texts[i % 1024]) {
                Ok(seen) => {
                    seconds += since(seen);
                    let text = httpdate::fmt_http_date(seen);
                    characters += text.len();
                    sum += text.as_bytes()[i % text.len()] as u64;
                }
                Err(_) => refused += 1,
            }
        } else {
            let text = httpdate::fmt_http_date(moments[i % 1024]);
            characters += text.len();
            sum += text.as_bytes()[i % text.len()] as u64;
            match httpdate::parse_http_date(&text) {
                Ok(seen) => seconds += since(seen),
                Err(_) => refused += 1,
            }
        }
    }
    println!("dates {count}\nrefused {refused}\nseconds {seconds}\ncharacters {characters}\nsum {sum}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if let ["parse", path] = words[..] {
        if let Err(e) = parse(path) {
            eprintln!("time: {path}: {e}");
            exit(1);
        }
        return;
    }
    let (way, count, kind) = match words[..] {
        [way, count, kind] => (way, count.parse::<u64>().ok(), kind),
        _ => ("", None, ""),
    };
    match (way, count, kind) {
        ("format", Some(count), "mixed" | "whole") => format(count, kind == "whole"),
        ("local", Some(count), "far" | "near") => local(count, kind == "near"),
        ("clock", Some(count), "steady") => steady(count),
        ("clock", Some(count), "wall") => wall(count),
        ("http-date", Some(count), "good" | "mixed") => http_date(count as usize, kind == "mixed"),
        _ => {
            eprintln!("{USAGE}");
            exit(2);
        }
    }
}
