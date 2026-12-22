// The sorts, `rounds` times on `count` items. No two items that are equal can be told apart, so they are the
// unstable ones, which the library's own page prefers where they can be had.

use crate::draw::{below, key_of};
use crate::lists::filled;
use crate::texts::names;

fn told(items: &[i64]) -> i64 {
    items.iter().step_by(items.len() / 9 + 1).fold(0i64, |sum, &item| sum.wrapping_mul(31).wrapping_add(item))
}

pub fn sort_numbers(count: i64, rounds: i64) -> i64 {
    let mut sum = 0i64;
    for round in 0..rounds {
        let mut items = Vec::new();
        for i in 0..count {
            items.push(key_of(round * count + i));
        }
        items.sort_unstable();
        sum = sum.wrapping_add(told(&items));
    }
    sum
}

pub fn sort_sorted(count: i64, rounds: i64) -> i64 {
    let mut items = filled(count);
    let mut sum = 0i64;
    for round in 0..rounds {
        items[0] = -round;
        items.sort_unstable();
        sum = sum.wrapping_add(told(&items));
    }
    sum
}

pub fn sort_texts(count: i64, rounds: i64) -> i64 {
    let from = names(count);
    let mut sum = 0;
    for round in 0..rounds {
        let mut items: Vec<&str> = Vec::new();
        for name in &from {
            items.push(name);
        }
        items.sort_unstable();
        for item in [items[(round % count) as usize], items[(count / 2) as usize]] {
            sum += i64::from(item.as_bytes()[item.len() - 1]);
        }
    }
    sum
}

struct Record {
    key: i64,
    // Moved with the record and never asked for, as most of a record is while it is sorted.
    #[allow(dead_code)]
    amount: f64,
    customer: i32,
    #[allow(dead_code)]
    status: i32,
}

pub fn sort_records(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for round in 0..rounds {
        let mut items = Vec::new();
        for i in 0..count {
            items.push(Record { key: key_of(round * count + i), amount: 1.5, customer: (i % 1000) as i32, status: 1 });
        }
        items.sort_unstable_by_key(|record| record.key);
        for place in [0, count / 2, count - 1] {
            sum += i64::from(items[place as usize].customer);
        }
    }
    sum
}

pub fn sort_nearly_sorted(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for round in 0..rounds {
        let mut items = Vec::new();
        for i in 0..count {
            let key = if i % 100 == 50 { below(round * count + i, count) * 2 + 1 } else { i * 2 };
            items.push(Record { key: key * 1000 + i % 1000, amount: 1.5, customer: (i % 1000) as i32, status: 1 });
        }
        items.sort_unstable_by_key(|record| record.key);
        for place in [count / 3, count / 2, count - 1] {
            sum += i64::from(items[place as usize].customer);
        }
    }
    sum
}
