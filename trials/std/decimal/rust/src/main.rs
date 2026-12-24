// `decimal` in Rust, on `rust_decimal` (choices 4042 to 4045, 4307). See ../sg/decimal.sg for what it
// prints.

use rust_decimal::{Decimal, RoundingStrategy::MidpointNearestEven};
use std::fmt::Write;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process::exit;

const USAGE: &str =
    "usage: decimal parse FILE SIZE | add COUNT SIZE | invoice COUNT SIZE | divide COUNT SIZE | write COUNT SIZE\nSIZE is short or long";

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

/// The prices, the short ones or the long.
fn price_list(long: bool) -> Vec<Decimal> {
    let mut random = SplitMix { state: 1 };
    (0..1024)
        .map(|_| {
            let mut price = Decimal::new(1 + (random.next() % 1000000) as i64, 2);
            if long {
                price += Decimal::new((random.next() % 10000000000000000) as i64, 18);
                if random.next() % 2 == 0 {
                    price = -price;
                }
            }
            price
        })
        .collect()
}

fn parse(path: &str, long: bool) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(65536, File::open(path)?);
    let mut line = String::new();
    let (mut count, mut total) = (0u64, Decimal::ZERO);
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        count += 1;
        match line.trim_end_matches('\n').parse::<Decimal>() {
            Ok(amount) => total += amount,
            Err(e) => {
                eprintln!("decimal: line {count}: {e}");
                exit(1);
            }
        }
    }
    println!("amounts {count}\ntotal {total:.0$}", if long { 18 } else { 4 });
    Ok(())
}

fn add(count: i64, long: bool) {
    let prices = price_list(long);
    let mut total = Decimal::ZERO;
    for i in 0..count {
        total += prices[(i % 1024) as usize];
    }
    println!("amounts {count}\ntotal {total:.0$}", if long { 18 } else { 2 });
}

fn invoice(count: i64, long: bool) {
    let prices = price_list(long);
    let kept = if long { 18 } else { 2 };
    let rates = [Decimal::new(1, 2), Decimal::new(10, 2), Decimal::new(20, 2)];
    let (mut net, mut tax) = (Decimal::ZERO, Decimal::ZERO);
    for i in 0..count {
        let line = prices[(i % 1024) as usize] * Decimal::from(1 + i % 100);
        net += line;
        tax += (line * rates[(i % 3) as usize]).round_dp_with_strategy(kept, MidpointNearestEven);
    }
    println!("lines {count}\nnet {net:.0$}\ntax {tax:.0$}\ntotal {1:.0$}", kept as usize, net + tax);
}

fn divide(count: i64, long: bool) {
    let prices = price_list(long);
    let kept = if long { 8 } else { 4 };
    let mut total = Decimal::ZERO;
    for i in 0..count {
        total += (prices[(i % 1024) as usize] / Decimal::from(1 + i % 100)).round_dp_with_strategy(kept, MidpointNearestEven);
    }
    println!("amounts {count}\ntotal {total:.0$}", kept as usize);
}

fn write(count: i64, long: bool) {
    let prices = price_list(long);
    let kept = if long { 18 } else { 2 };
    let mut text = String::with_capacity(32);
    let (mut bytes, mut sum) = (0usize, 0u64);
    for i in 0..count as usize {
        text.clear();
        write!(text, "{:.1$}", prices[i % 1024], kept).unwrap();
        bytes += text.len();
        sum += text.as_bytes()[i % text.len()] as u64;
    }
    println!("amounts {count}\nbytes {bytes}\nsum {sum}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (way, of, long) = match words[..] {
        [way, of, size @ ("short" | "long")] => (way, of, size == "long"),
        _ => ("", "", false),
    };
    if way == "parse" {
        if let Err(e) = parse(of, long) {
            eprintln!("decimal: {of}: {e}");
            exit(1);
        }
        return;
    }
    match (way, of.parse::<i64>()) {
        ("add", Ok(count @ 0..)) => add(count, long),
        ("invoice", Ok(count @ 0..)) => invoice(count, long),
        ("divide", Ok(count @ 0..)) => divide(count, long),
        ("write", Ok(count @ 0..)) => write(count, long),
        _ => {
            eprintln!("{USAGE}");
            exit(2);
        }
    }
}
