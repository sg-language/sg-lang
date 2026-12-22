// `uuid` in Rust, on the crate `uuid` (choices 4042 to 4045). See ../sg/uuid.sg for what it prints.

use std::process::exit;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const USAGE: &str = "usage: uuid v4 COUNT | v7 COUNT | write COUNT | read COUNT | sort COUNT";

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

fn v4(count: i64) {
    let (mut ones, mut named) = (0i64, true);
    for _ in 0..count {
        let id = Uuid::new_v4();
        let (high, low) = id.as_u64_pair();
        ones += (high.count_ones() + low.count_ones()) as i64;
        let bytes = id.as_bytes();
        named &= bytes[6] >> 4 == 4 && bytes[8] >> 6 == 2;
    }
    let off = ones - 63 * count;
    println!("ids {count}\nnamed {named}\nbits near half {}", off * off <= 36 * 61 * count / 2);
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64
}

fn v7(count: i64) {
    let (mut ones, mut named, mut in_time) = (0i64, true, true);
    let start = now();
    for _ in 0..count {
        let id = Uuid::now_v7();
        let (high, low) = id.as_u64_pair();
        ones += (low as u32).count_ones() as i64;
        let bytes = id.as_bytes();
        named &= bytes[6] >> 4 == 7 && bytes[8] >> 6 == 2;
        in_time &= (high >> 16) as i64 >= start;
    }
    let off = ones - 16 * count;
    println!("ids {count}\nnamed {named}\nin time {in_time}\nbits near half {}", off * off <= 36 * 8 * count);
}

fn write(count: i64) {
    let mut random = SplitMix { state: 1 };
    let mut text = [0u8; 36];
    let (mut characters, mut sum) = (0i64, 0i64);
    for i in 0..count {
        let written = drawn(&mut random).hyphenated().encode_lower(&mut text);
        characters += written.len() as i64;
        sum += written.as_bytes()[(i % 36) as usize] as i64;
    }
    println!("ids {count}\ncharacters {characters}\nsum {sum}");
}

fn read(count: i64) {
    let mut random = SplitMix { state: 1 };
    let texts: Vec<String> = (0..1024).map(|_| drawn(&mut random).to_string()).collect();
    let mut sum = 0i64;
    for i in 0..count {
        match Uuid::parse_str(&texts[(i % 1024) as usize]) {
            Ok(id) => sum += id.as_bytes()[(i % 16) as usize] as i64,
            Err(e) => {
                eprintln!("uuid: {e}");
                exit(1);
            }
        }
    }
    println!("ids {count}\nsum {sum}");
}

fn sort(count: i64) {
    let mut random = SplitMix { state: 1 };
    let mut ids: Vec<Uuid> = (0..count).map(|_| drawn(&mut random)).collect();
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
    let known = args.len() == 2 && matches!(args[0].as_str(), "v4" | "v7" | "write" | "read" | "sort");
    let count = if known { args[1].parse::<i64>().unwrap_or(-1) } else { -1 };
    if count < 0 {
        eprintln!("{USAGE}");
        exit(2);
    }
    match args[0].as_str() {
        "v4" => v4(count),
        "v7" => v7(count),
        "write" => write(count),
        "read" => read(count),
        _ => sort(count),
    }
}
