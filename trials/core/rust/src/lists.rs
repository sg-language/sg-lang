// The operations of a `Vec`, `rounds` times on `count` items.

use crate::draw::below;
use crate::texts::names;

pub fn filled(count: i64) -> Vec<i64> {
    let mut items = Vec::new();
    for i in 0..count {
        items.push(i);
    }
    items
}

pub fn list_add(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for _ in 0..rounds {
        let items = filled(count);
        sum += items.len() as i64 + items[items.len() / 2];
    }
    sum
}

pub fn list_remove_last(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for _ in 0..rounds {
        let mut items = filled(count);
        while let Some(last) = items.pop() {
            sum += last;
        }
    }
    sum
}

pub fn list_insert(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for _ in 0..rounds {
        let mut items = Vec::new();
        for i in 0..count {
            items.insert(items.len() / 2, i);
        }
        sum += items[0] + items[items.len() / 3];
    }
    sum
}

pub fn list_remove_at(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for round in 0..rounds {
        let mut items = filled(count);
        for i in 0..count {
            sum += items.remove(items.len() / 2) * (i % 2 + round % 2);
        }
    }
    sum
}

pub fn list_index(count: i64, rounds: i64) -> i64 {
    let items = filled(count);
    let mut places = Vec::new();
    for i in 0..count {
        places.push(below(i, count) as u32);
    }
    let mut sum = 0;
    for round in 0..rounds {
        for &place in &places {
            sum += items[place as usize] ^ round;
        }
    }
    sum
}

pub fn list_loop(count: i64, rounds: i64) -> i64 {
    let items = filled(count);
    let mut sum = 0;
    for round in 0..rounds {
        for item in &items {
            sum += item ^ round;
        }
    }
    sum
}

pub fn list_index_of(count: i64, rounds: i64) -> i64 {
    let items = filled(count);
    let mut sum = 0;
    for round in 0..rounds {
        let wanted = count - 1 - round % (count / 10 + 1);
        sum += items.iter().position(|&item| item == wanted).map_or(-1, |place| place as i64);
    }
    sum
}

pub fn list_clone(count: i64, rounds: i64) -> i64 {
    let items = filled(count);
    let mut sum = 0;
    for round in 0..rounds {
        let mut copy = items.clone();
        copy[0] = round;
        sum += copy[0] + copy[copy.len() / 2];
    }
    sum
}

pub fn list_clone_texts(count: i64, rounds: i64) -> i64 {
    let items = names(count);
    let mut sum = 0;
    for round in 0..rounds {
        let copy = items.clone();
        sum += copy[(round % count) as usize].len() as i64;
    }
    sum
}
