// The operations of a `String`, `rounds` times on `count` pieces.

use crate::draw::{below, key_of, mixed};
use std::fmt::Write;

// Texts like `ada.4417.12`, each of its own.
pub fn names(count: i64) -> Vec<String> {
    let first = ["ada", "grace", "linus", "ayşe", "barbara", "zoë", "margaret", "alan"];
    let mut made = Vec::new();
    for i in 0..count {
        let key = mixed(i as u64);
        made.push(format!("{}.{}.{i}", first[(key % 8) as usize], key >> 40));
    }
    made
}

fn words_with_commas(count: i64) -> String {
    let words = ["order", "late", "gift", "café", "leave", "door", "straße", "paid"];
    let mut text = String::new();
    for i in 0..count {
        if i > 0 {
            text.push(',');
        }
        text.push_str(words[below(i, 8) as usize]);
    }
    text
}

pub fn text_write(count: i64, rounds: i64) -> i64 {
    let words = ["order", "late", "gift", "café"];
    let mut sum = 0;
    for _ in 0..rounds {
        let mut text = String::new();
        for i in 0..count {
            text.push_str(words[(i % 4) as usize]);
        }
        sum += text.len() as i64 + i64::from(text.as_bytes()[text.len() / 2]);
    }
    sum
}

pub fn text_join(count: i64, rounds: i64) -> i64 {
    let from = names(count);
    let mut sum = 0;
    for _ in 0..rounds {
        for name in &from {
            let joined = format!("user:{name}:profile");
            sum += joined.len() as i64;
        }
    }
    sum
}

pub fn text_find(count: i64, rounds: i64) -> i64 {
    let sought = ["missing", "returned", "refused", "delivered", "lost", "draft", "parcel", "closed"];
    let text = words_with_commas(count) + "," + &sought.join(",");
    let mut sum = 0;
    for round in 0..rounds {
        sum += text.find(sought[(round % 8) as usize]).map_or(-1, |place| place as i64);
    }
    sum
}

pub fn text_split(count: i64, rounds: i64) -> i64 {
    let text = words_with_commas(count);
    let mut sum = 0;
    for round in 0..rounds {
        for part in text.split(',') {
            sum += part.len() as i64 ^ round;
        }
    }
    sum
}

pub fn text_replace(count: i64, rounds: i64) -> i64 {
    let text = words_with_commas(count);
    let mut sum = 0;
    for _ in 0..rounds {
        let changed = text.replace("gift", "present");
        sum += changed.len() as i64;
    }
    sum
}

pub fn text_upper(count: i64, rounds: i64) -> i64 {
    let text = words_with_commas(count).replace('ß', "s");
    let mut sum = 0;
    for _ in 0..rounds {
        let changed = text.to_uppercase();
        sum += changed.len() as i64 + i64::from(changed.as_bytes()[changed.len() / 2]);
    }
    sum
}

pub fn text_characters(count: i64, rounds: i64) -> i64 {
    let text = words_with_commas(count);
    let mut sum = 0;
    for round in 0..rounds {
        for character in text.chars() {
            sum += i64::from(u32::from(character)) ^ round;
        }
    }
    sum
}

pub fn text_to_number(count: i64, rounds: i64) -> i64 {
    let mut texts = Vec::new();
    for i in 0..count {
        texts.push((key_of(i) >> (i % 60)).to_string());
    }
    let mut sum = 0i64;
    for round in 0..rounds {
        for text in &texts {
            sum = sum.wrapping_add(text.parse().unwrap_or(0) ^ round);
        }
    }
    sum
}

pub fn text_from_number(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    let mut text = String::new();
    for _ in 0..rounds {
        for i in 0..count {
            text.clear();
            let _ = write!(text, "{}", key_of(i) >> (i % 60));
            sum += text.len() as i64;
        }
    }
    sum
}

pub fn text_compare(count: i64, rounds: i64) -> i64 {
    let texts = names(count);
    let others = texts.clone();
    let mut sum = 0;
    for round in 0..rounds {
        for i in 1..texts.len() {
            if texts[i] == others[i] {
                sum += round;
            }
            if texts[i - 1].cmp(&others[i]).is_lt() {
                sum += 1;
            }
        }
    }
    sum
}
