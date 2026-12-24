// `date` in Rust, on `chrono` (choices 3929, 4042 to 4045, 4047, 4307). See ../sg/date.sg for what it
// prints.

use chrono::{Datelike, Days, Months, NaiveDate, NaiveTime, TimeDelta, Timelike, Weekday};
use std::fmt::Write;
use std::process::exit;

const USAGE: &str =
    "usage: date parse COUNT SPAN | write COUNT SPAN | days COUNT SPAN | months COUNT SPAN | times COUNT SPAN\nSPAN is far or near";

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

fn some_days(near: bool) -> Vec<NaiveDate> {
    let mut random = SplitMix { state: 1 };
    let first = NaiveDate::from_ymd_opt(2024, 1, 1).expect("a day of the calendar");
    (0..1024)
        .map(|_| {
            if near {
                return first + Days::new(random.below(1827) as u64);
            }
            let (year, month) = (1900 + random.below(300) as i32, 1 + random.below(12));
            NaiveDate::from_ymd_opt(year, month, 1 + random.below(28)).expect("a day of the calendar")
        })
        .collect()
}

fn parse(count: usize, near: bool) {
    let texts: Vec<String> = some_days(near).iter().map(NaiveDate::to_string).collect();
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

fn write(count: usize, near: bool) {
    let days = some_days(near);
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

fn days(count: usize, near: bool) {
    let list = some_days(near);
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

fn months(count: usize, near: bool) {
    // The languages end a month past its last day in ways of their own.
    let list: Vec<NaiveDate> = some_days(near).iter().map(|day| *day - Days::new(day.day().saturating_sub(28) as u64)).collect();
    let mut sum = 0i64;
    for i in 0..count {
        let step = i as i64 % 49 - 24;
        let day = list[i % 1024];
        let moved = if step < 0 { day - Months::new(-step as u32) } else { day + Months::new(step as u32) };
        sum += moved.year() as i64 * 12 + moved.month() as i64;
    }
    println!("steps {count}\nsum {sum}");
}

fn times(count: usize, near: bool) {
    let mut random = SplitMix { state: 1 };
    let texts: Vec<String> = (0..1024)
        .map(|_| {
            let (hour, minute, second) = (random.below(24), random.below(60), random.below(60));
            if near {
                format!("{hour:02}:{minute:02}:{second:02}")
            } else {
                format!("{hour:02}:{minute:02}:{second:02}.{:03}", 1 + random.below(999))
            }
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
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let (way, count, near) = match words[..] {
        [way, count, span @ ("far" | "near")] => (way, count.parse::<usize>().ok(), span == "near"),
        _ => ("", None, false),
    };
    match (way, count) {
        ("parse", Some(count)) => parse(count, near),
        ("write", Some(count)) => write(count, near),
        ("days", Some(count)) => days(count, near),
        ("months", Some(count)) => months(count, near),
        ("times", Some(count)) => times(count, near),
        _ => {
            eprintln!("{USAGE}");
            exit(2);
        }
    }
}
