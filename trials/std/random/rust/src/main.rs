//! `random` in Rust, on `rand` (choices 1667, 1669, 4318). The generator is `rand_xoshiro`'s `Xoshiro256StarStar`, from
//! `seed_from_u64`, which is SG's: xoshiro256** with its state set by SplitMix64, so the numbers of 64 bits are the same.
//! See ../sg/random.sg for the ways of using it and what it prints.

use rand::seq::SliceRandom;
use rand::{Rng, RngExt, SeedableRng};
use rand_xoshiro::Xoshiro256StarStar;
use std::process::exit;

#[cfg_attr(not(feature = "thread-rng"), path = "with_sys.rs")]
#[cfg_attr(feature = "thread-rng", path = "with_thread.rs")]
mod secret;

const USAGE: &str = "usage: random numbers COUNT | mixed COUNT | range COUNT thousand|wide | fill MEGABYTES PIECE | doubles COUNT | pi COUNT | shuffle ITEMS TIMES | tokens COUNT BYTES | codes COUNT 6|12";
/// Just past a power of two.
const WIDE: i64 = (1 << 62) + 1;

fn numbers(count: i64) {
    let mut random = Xoshiro256StarStar::seed_from_u64(1);
    let mut ones = 0i64;
    for _ in 0..count {
        ones += random.next_u64().count_ones() as i64;
    }
    let off = ones - 32 * count;
    println!("numbers {count}\nbits near half {}", off * off <= 36 * 16 * count);
}

fn mixed(count: i64) {
    let mut random: Xoshiro256StarStar = rand::make_rng();
    let (mut eyes, mut hits, mut heads) = (0i64, 0i64, 0i64);
    for _ in 0..count {
        eyes += random.random_range(1..7i32) as i64;
        if random.random::<f64>() < 0.25 {
            hits += 1;
        }
        if random.random::<bool>() {
            heads += 1;
        }
    }
    let (off_eyes, off_hits, off_heads) = (2 * eyes - 7 * count, 4 * hits - count, 2 * heads - count);
    println!(
        "rounds {count}\ndice near {}\nhits near {}\nheads near {}",
        off_eyes * off_eyes <= 420 * count,
        off_hits * off_hits <= 108 * count,
        off_heads * off_heads <= 36 * count
    );
}

fn near(bars: &[i64], expected: i64) -> bool {
    bars.iter().all(|&bar| (bar - expected) * (bar - expected) <= 36 * expected + 36)
}

fn range(count: i64, wide: bool) {
    let mut random = Xoshiro256StarStar::seed_from_u64(1);
    let mut bars = [0i64; 1000];
    if wide {
        for _ in 0..count {
            bars[(random.random_range(0..WIDE) / (WIDE / 1000 + 1)) as usize] += 1;
        }
    } else {
        for _ in 0..count {
            bars[random.random_range(0..1000i32) as usize] += 1;
        }
    }
    println!("numbers {count}\nbars 1000\nevery bar near {}", near(&bars, count / 1000));
}

fn fill(megabytes: i64, piece: usize) {
    let mut random = Xoshiro256StarStar::seed_from_u64(1);
    let mut buffer = vec![0u8; piece];
    let rounds = megabytes * 1048576 / piece as i64;
    let (mut sum, mut seen) = (0i64, 0i64);
    for _ in 0..rounds {
        random.fill_bytes(&mut buffer);
        for &b in buffer.iter().step_by(64) {
            sum += b as i64;
            seen += 1;
        }
    }
    let off = 2 * sum - 255 * seen;
    println!("bytes {}\nmean near {}", rounds * piece as i64, off * off <= 786420 * seen);
}

fn doubles(count: i64) {
    let mut random = Xoshiro256StarStar::seed_from_u64(1);
    let mut sum = 0.0;
    for _ in 0..count {
        sum += random.random::<f64>();
    }
    let off = sum - count as f64 / 2.0;
    println!("numbers {count}\nmean near {}", off * off <= 3.0 * count as f64);
}

fn pi(count: i64) {
    let mut random = Xoshiro256StarStar::seed_from_u64(1);
    let mut inside = 0i64;
    for _ in 0..count {
        let (x, y) = (random.random::<f64>(), random.random::<f64>());
        if x * x + y * y < 1.0 {
            inside += 1;
        }
    }
    let off = inside as f64 - std::f64::consts::FRAC_PI_4 * count as f64;
    println!("points {count}\ninside near {}", off * off <= 6.0677 * count as f64);
}

fn shuffle(count: i32, times: i64) {
    let mut random = Xoshiro256StarStar::seed_from_u64(1);
    let mut items: Vec<i32> = (0..count).collect();
    let (mut sum, mut stayed) = (0i64, 0i64);
    for _ in 0..times {
        items.shuffle(&mut random);
        for (i, &item) in items.iter().enumerate() {
            sum += item as i64;
            if item as usize == i {
                stayed += 1;
            }
        }
    }
    let off = stayed - times;
    println!("items {count}\ntimes {times}\nsum {sum}\nstayed near {}", off * off <= 36 * times + 36);
}

fn tokens(count: i64, length: usize) {
    let mut bytes = vec![0u8; length];
    let mut text = vec![0u8; 2 * length];
    let (mut characters, mut hex) = (0i64, true);
    for _ in 0..count {
        secret::fill(&mut bytes);
        hex::encode_to_slice(&bytes, &mut text).unwrap();
        characters += text.len() as i64;
        hex &= text.iter().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(c));
    }
    println!("tokens {count}\ncharacters {characters}\nhex {hex}");
}

fn codes(count: i64, twelve: bool) {
    let mut bars = [0i64; 10];
    if twelve {
        for _ in 0..count {
            bars[(secret::below_long(1_000_000_000_000) / 100_000_000_000) as usize] += 1;
        }
    } else {
        for _ in 0..count {
            bars[(secret::below(1_000_000) / 100_000) as usize] += 1;
        }
    }
    println!("codes {count}\nevery first digit near {}", near(&bars, count / 10));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let count = if words.len() > 1 { words[1].parse::<i64>().unwrap_or(-1) } else { -1 };
    let second = if words.len() == 3 { words[2].parse::<i32>().unwrap_or(-1) } else { -1 };
    match words[..] {
        ["numbers", _] if count >= 0 => numbers(count),
        ["mixed", _] if count >= 0 => mixed(count),
        ["doubles", _] if count >= 0 => doubles(count),
        ["pi", _] if count >= 0 => pi(count),
        ["range", _, how @ ("thousand" | "wide")] if count >= 0 => range(count, how == "wide"),
        ["fill", _, _] if count >= 0 && second > 0 && 1048576 % second == 0 => fill(count, second as usize),
        ["shuffle", _, _] if (0..=i32::MAX as i64).contains(&count) && second >= 0 => shuffle(count as i32, second as i64),
        ["tokens", _, _] if count >= 0 && (1..=1024).contains(&second) => tokens(count, second as usize),
        ["codes", _, "6" | "12"] if count >= 0 => codes(count, second == 12),
        _ => {
            eprintln!("{USAGE}");
            exit(2);
        }
    }
}
