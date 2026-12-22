// `decimal` in Rust, on `rust_decimal` (choices 4042 to 4045). See ../sg/decimal.sg for what it
// prints.

use rust_decimal::{Decimal, RoundingStrategy::MidpointNearestEven};
use std::fmt::Write;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process::exit;

const USAGE: &str = "usage: decimal parse FILE | add COUNT | invoice COUNT | divide COUNT | write COUNT";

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

fn price_list() -> Vec<Decimal> {
    let mut random = SplitMix { state: 1 };
    (0..1024).map(|_| Decimal::new(1 + (random.next() % 1000000) as i64, 2)).collect()
}

fn parse(path: &str) -> io::Result<()> {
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
    println!("amounts {count}\ntotal {total:.4}");
    Ok(())
}

fn add(count: i64) {
    let prices = price_list();
    let mut total = Decimal::ZERO;
    for i in 0..count {
        total += prices[(i % 1024) as usize];
    }
    println!("amounts {count}\ntotal {total:.2}");
}

fn invoice(count: i64) {
    let prices = price_list();
    let rates = [Decimal::new(1, 2), Decimal::new(10, 2), Decimal::new(20, 2)];
    let (mut net, mut tax) = (Decimal::ZERO, Decimal::ZERO);
    for i in 0..count {
        let line = prices[(i % 1024) as usize] * Decimal::from(1 + i % 100);
        net += line;
        tax += (line * rates[(i % 3) as usize]).round_dp_with_strategy(2, MidpointNearestEven);
    }
    println!("lines {count}\nnet {net:.2}\ntax {tax:.2}\ntotal {:.2}", net + tax);
}

fn divide(count: i64) {
    let prices = price_list();
    let mut total = Decimal::ZERO;
    for i in 0..count {
        total += (prices[(i % 1024) as usize] / Decimal::from(1 + i % 100)).round_dp_with_strategy(4, MidpointNearestEven);
    }
    println!("amounts {count}\ntotal {total:.4}");
}

fn write(count: i64) {
    let prices = price_list();
    let mut text = String::with_capacity(32);
    let (mut bytes, mut sum) = (0usize, 0u64);
    for i in 0..count as usize {
        text.clear();
        write!(text, "{:.2}", prices[i % 1024]).unwrap();
        bytes += text.len();
        sum += text.as_bytes()[i % text.len()] as u64;
    }
    println!("amounts {count}\nbytes {bytes}\nsum {sum}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 2 && args[0] == "parse" {
        if let Err(e) = parse(&args[1]) {
            eprintln!("decimal: {}: {e}", args[1]);
            exit(1);
        }
        return;
    }
    let known = args.len() == 2 && matches!(args[0].as_str(), "add" | "invoice" | "divide" | "write");
    let count = if known { args[1].parse::<i64>().unwrap_or(-1) } else { -1 };
    if count < 0 {
        eprintln!("{USAGE}");
        exit(2);
    }
    match args[0].as_str() {
        "add" => add(count),
        "invoice" => invoice(count),
        "divide" => divide(count),
        _ => write(count),
    }
}
