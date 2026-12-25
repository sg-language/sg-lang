// `uuid` in Rust, on the crate `uuid` (choices 4042 to 4045, 4306). See ../sg/uuid.sg for what it prints.

use std::process::exit;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const USAGE: &str = "usage: uuid v4|v7|write COUNT alone|batches | read COUNT good|mixed|late | sort COUNT v4|v7|owners";

struct SplitMix {
    state: u64,
}

impl SplitMix {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
}

fn drawn(random: &mut SplitMix) -> Uuid {
    let mut bytes = [0u8; 16];
    bytes[..8].copy_from_slice(&random.next().to_be_bytes());
    bytes[8..].copy_from_slice(&random.next().to_be_bytes());
    bytes[6] = bytes[6] & 0x0F | 0x40;
    bytes[8] = bytes[8] & 0x3F | 0x80;
    Uuid::from_bytes(bytes)
}

/// What is asked of the ids `v4` made.
struct Seen {
    ones: i64,
    named: bool,
}

impl Seen {
    fn look(&mut self, id: &Uuid) {
        let (high, low) = id.as_u64_pair();
        self.ones += (high.count_ones() + low.count_ones()) as i64;
        let bytes = id.as_bytes();
        self.named &= bytes[6] >> 4 == 4 && bytes[8] >> 6 == 2;
    }
}

/// `count` ids made by `make`, each given to `look`: one by one, or 1,000 at a time into a list.
fn each(count: i64, batches: bool, make: impl Fn() -> Uuid, mut look: impl FnMut(&Uuid)) {
    if batches {
        let mut ids = Vec::with_capacity(1000);
        let mut left = count;
        while left > 0 {
            ids.clear();
            for _ in 0..left.min(1000) {
                ids.push(make());
            }
            for id in &ids {
                look(id);
            }
            left -= 1000;
        }
    } else {
        for _ in 0..count {
            look(&make());
        }
    }
}

fn v4(count: i64, batches: bool) {
    let mut seen = Seen { ones: 0, named: true };
    each(count, batches, Uuid::new_v4, |id| seen.look(id));
    let off = seen.ones - 63 * count;
    println!("ids {count}\nnamed {}\nbits near half {}", seen.named, off * off <= 36 * 61 * count / 2);
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64
}

/// What is asked of the ids `v7` made.
struct Timed {
    ones: i64,
    named: bool,
    in_time: bool,
    start: i64,
}

impl Timed {
    fn look(&mut self, id: &Uuid) {
        let (high, low) = id.as_u64_pair();
        self.ones += (low as u32).count_ones() as i64;
        let bytes = id.as_bytes();
        self.named &= bytes[6] >> 4 == 7 && bytes[8] >> 6 == 2;
        self.in_time &= (high >> 16) as i64 >= self.start;
    }
}

fn v7(count: i64, batches: bool) {
    let mut timed = Timed { ones: 0, named: true, in_time: true, start: now() };
    each(count, batches, Uuid::now_v7, |id| timed.look(id));
    let off = timed.ones - 16 * count;
    println!("ids {count}\nnamed {}\nin time {}\nbits near half {}", timed.named, timed.in_time, off * off <= 36 * 8 * count);
}

fn write(count: i64, batches: bool) {
    let mut random = SplitMix { state: 1 };
    let mut buffer = [0u8; 36];
    let (mut characters, mut sum) = (0i64, 0i64);
    if batches {
        let mut text = String::with_capacity(37000);
        for i in 0..count {
            if i % 1000 == 0 {
                text.clear();
            }
            let at = text.len();
            text.push_str(drawn(&mut random).hyphenated().encode_lower(&mut buffer));
            text.push(',');
            characters += (text.len() - at) as i64;
            sum += text.as_bytes()[at + (i % 37) as usize] as i64;
        }
    } else {
        for i in 0..count {
            let written = drawn(&mut random).hyphenated().encode_lower(&mut buffer);
            characters += written.len() as i64;
            sum += written.as_bytes()[(i % 36) as usize] as i64;
        }
    }
    println!("ids {count}\ncharacters {characters}\nsum {sum}");
}

/// The text of an id in capitals, one in four made into none, as ../../sg/uuid.sg says.
fn spoiled(random: &mut SplitMix, i: usize) -> String {
    let mut text = drawn(random).to_string().to_ascii_uppercase();
    if i % 4 == 3 {
        match i / 4 % 4 {
            0 => {
                let at = (random.next() % 36) as usize;
                text.replace_range(at..at + 1, "G");
            }
            1 => text.truncate(35),
            2 => text.push('0'),
            _ => text.replace_range(13..14, "_"),
        }
    }
    text
}

/// The text of an id in small letters or in capitals, by turns; in two of four the last character is no digit.
fn late(random: &mut SplitMix, i: usize) -> String {
    let mut text = drawn(random).to_string();
    if i % 4 >= 2 {
        text.replace_range(35..36, "g");
    }
    if i % 2 == 1 { text.to_ascii_uppercase() } else { text }
}

fn read(count: i64, form: &str) {
    let mut random = SplitMix { state: 1 };
    let texts: Vec<String> = (0..1024)
        .map(|i| match form {
            "mixed" => spoiled(&mut random, i),
            "late" => late(&mut random, i),
            _ => drawn(&mut random).to_string(),
        })
        .collect();
    let (mut refused, mut sum) = (0i64, 0i64);
    for i in 0..count {
        match Uuid::parse_str(&texts[(i % 1024) as usize]) {
            Ok(id) => sum += id.as_bytes()[(i % 16) as usize] as i64,
            Err(_) => refused += 1,
        }
    }
    println!("ids {count}\nrefused {refused}\nsum {sum}");
}

/// The id number `i` of version 7 of several machines whose clocks are some milliseconds apart.
fn later(random: &mut SplitMix, i: i64) -> Uuid {
    let bits = random.next();
    let at = 1798102800000 + (i / 4) as u64 + (bits >> 61);
    Uuid::from_u64_pair(at << 16 | 0x7000 | bits & 0xFFF, random.next() & 0x3FFF_FFFF_FFFF_FFFF | 0x8000_0000_0000_0000)
}

fn sort(count: i64, form: &str) {
    let mut random = SplitMix { state: 1 };
    let owners: Vec<Uuid> = (0..if form == "owners" { 1000 } else { 0 }).map(|_| drawn(&mut random)).collect();
    let mut ids: Vec<Uuid> = (0..count)
        .map(|i| match form {
            "v7" => later(&mut random, i),
            "owners" => owners[(random.next() % 1000) as usize],
            _ => drawn(&mut random),
        })
        .collect();
    ids.sort_unstable();
    println!("ids {count}");
    for tenth in 0..10 {
        if let Some(id) = ids.get(ids.len() * tenth / 10) {
            println!("{id}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if let [way, count, form] = words[..]
        && let Ok(count @ 0..) = count.parse::<i64>()
    {
        match (way, form) {
            ("v4", "alone" | "batches") => return v4(count, form == "batches"),
            ("v7", "alone" | "batches") => return v7(count, form == "batches"),
            ("write", "alone" | "batches") => return write(count, form == "batches"),
            ("read", "good" | "mixed" | "late") => return read(count, form),
            ("sort", "v4" | "v7" | "owners") => return sort(count, form),
            _ => {}
        }
    }
    eprintln!("{USAGE}");
    exit(2);
}
