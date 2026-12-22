// `date` in Rust, on `chrono` (choices 3929, 4042 to 4045, 4047). See ../sg/date.sg for what it
// prints.

use chrono::{Datelike, Days, Months, NaiveDate, NaiveTime, TimeDelta, Timelike, Weekday};
use std::fmt::Write;
use std::process::exit;

const USAGE: &str = "usage: date parse COUNT | write COUNT | days COUNT | months COUNT | times COUNT";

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

    fn below(&mut self, count: u64) -> u32 {
        (self.next() % count) as u32
    }
}

fn some_days() -> Vec<NaiveDate> {
    let mut random = SplitMix { state: 1 };
    (0..1024)
        .map(|_| {
            let (year, month) = (1900 + random.below(300) as i32, 1 + random.below(12));
            NaiveDate::from_ymd_opt(year, month, 1 + random.below(28)).expect("a day of the calendar")
        })
        .collect()
}

fn parse(count: usize) {
    let texts: Vec<String> = some_days().iter().map(NaiveDate::to_string).collect();
    let mut sum = 0i64;
    for i in 0..count {
        match texts[i % 1024].parse::<NaiveDate>() {
            Ok(day) => sum += day.year() as i64 * 10000 + day.month() as i64 * 100 + day.day() as i64,
            Err(e) => {
                eprintln!("date: {e}");
                exit(1);
            }
        }
    }
    println!("days {count}\nsum {sum}");
}

fn write(count: usize) {
    let days = some_days();
    let mut text = String::with_capacity(16);
    let (mut bytes, mut sum) = (0, 0u64);
    for i in 0..count {
        text.clear();
        write!(text, "{}", days[i % 1024]).unwrap();
        bytes += text.len();
        sum += text.as_bytes()[i % text.len()] as u64;
    }
    println!("days {count}\nbytes {bytes}\nsum {sum}");
}

fn days(count: usize) {
    let list = some_days();
    let (mut between, mut sundays, mut sum) = (0i64, 0i64, 0i64);
    for i in 0..count {
        let (day, other) = (list[i % 1024], list[i * 7 % 1024]);
        let step = i as i64 % 121 - 60;
        let moved = if step < 0 { day - Days::new(-step as u64) } else { day + Days::new(step as u64) };
        between += (moved - other).num_days();
        sundays += (moved.weekday() == Weekday::Sun) as i64;
        sum += moved.day() as i64;
    }
    println!("steps {count}\nbetween {between}\nsundays {sundays}\nsum {sum}");
}

fn months(count: usize) {
    let list = some_days();
    let mut sum = 0i64;
    for i in 0..count {
        let step = i as i64 % 49 - 24;
        let day = list[i % 1024];
        let moved = if step < 0 { day - Months::new(-step as u32) } else { day + Months::new(step as u32) };
        sum += moved.year() as i64 * 12 + moved.month() as i64;
    }
    println!("steps {count}\nsum {sum}");
}

fn times(count: usize) {
    let mut random = SplitMix { state: 1 };
    let texts: Vec<String> = (0..1024)
        .map(|_| {
            let (hour, minute, second) = (random.below(24), random.below(60), random.below(60));
            format!("{hour:02}:{minute:02}:{second:02}.{:03}", 1 + random.below(999))
        })
        .collect();
    let mut sum = 0i64;
    for i in 0..count {
        match texts[i % 1024].parse::<NaiveTime>() {
            Ok(time) => {
                let later = time + TimeDelta::seconds(i as i64 % 100000);
                sum += later.num_seconds_from_midnight() as i64 + later.nanosecond() as i64 / 1000000;
            }
            Err(e) => {
                eprintln!("date: {e}");
                exit(1);
            }
        }
    }
    println!("times {count}\nsum {sum}");
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let count = if args.len() == 2 { args[1].parse::<usize>().ok() } else { None };
    match (args.first().map(String::as_str), count) {
        (Some("parse"), Some(count)) => parse(count),
        (Some("write"), Some(count)) => write(count),
        (Some("days"), Some(count)) => days(count),
        (Some("months"), Some(count)) => months(count),
        (Some("times"), Some(count)) => times(count),
        _ => {
            eprintln!("{USAGE}");
            exit(2);
        }
    }
}
