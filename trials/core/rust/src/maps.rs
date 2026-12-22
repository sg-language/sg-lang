// The operations of a `HashMap` and of a `HashSet`, `rounds` times on `count` keys, which come in no order.

use crate::collections::{HashMap, HashSet};
use crate::draw::{below, key_of};
use crate::texts::names;

fn mapped(count: i64) -> HashMap<i64, i64> {
    let mut map = HashMap::default();
    for i in 0..count {
        map.insert(key_of(i), i);
    }
    map
}

pub fn map_add(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for round in 0..rounds {
        let map = mapped(count);
        sum += map.len() as i64 + map[&key_of(round % count)];
    }
    sum
}

pub fn map_find(count: i64, rounds: i64) -> i64 {
    let map = mapped(count);
    let mut sum = 0;
    for round in 0..rounds {
        for i in 0..count {
            sum += map.get(&key_of(i)).copied().unwrap_or(0) ^ round;
        }
    }
    sum
}

pub fn map_miss(count: i64, rounds: i64) -> i64 {
    let map = mapped(count);
    let mut missing = 0;
    for round in 0..rounds {
        for i in 0..count {
            if !map.contains_key(&key_of((round + 1) * count + i)) {
                missing += 1;
            }
        }
    }
    missing
}

pub fn map_remove(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for _ in 0..rounds {
        let mut map = mapped(count);
        for i in 0..count {
            sum += map.remove(&key_of(i)).unwrap_or(0);
        }
        sum += map.len() as i64;
    }
    sum
}

pub fn map_loop(count: i64, rounds: i64) -> i64 {
    let map = mapped(count);
    let mut sum = 0;
    for round in 0..rounds {
        for value in map.values() {
            sum += value ^ round;
        }
    }
    sum
}

pub fn map_count(count: i64, rounds: i64) -> i64 {
    let mut map: HashMap<i64, i64> = HashMap::default();
    for i in 0..count * rounds {
        *map.entry(below(i, count)).or_insert(0) += 1;
    }
    map.len() as i64 + map.values().max().copied().unwrap_or(0)
}

fn mapped_texts(keys: &[String]) -> HashMap<String, i64> {
    let mut map = HashMap::default();
    for (place, key) in keys.iter().enumerate() {
        map.insert(key.clone(), place as i64);
    }
    map
}

pub fn map_add_texts(count: i64, rounds: i64) -> i64 {
    let keys = names(count);
    let mut sum = 0;
    for round in 0..rounds {
        let map = mapped_texts(&keys);
        sum += map.len() as i64 + map[&keys[(round % count) as usize]];
    }
    sum
}

pub fn map_find_texts(count: i64, rounds: i64) -> i64 {
    let keys = names(count);
    let map = mapped_texts(&keys);
    let mut sum = 0;
    for round in 0..rounds {
        for key in &keys {
            sum += map.get(key).copied().unwrap_or(0) ^ round;
        }
    }
    sum
}

pub fn set_add(count: i64, rounds: i64) -> i64 {
    let mut added = 0;
    for round in 0..rounds {
        let mut set: HashSet<i64> = HashSet::default();
        for i in 0..count {
            if set.insert(below(round * count + i, count / 2 + 1)) {
                added += 1;
            }
        }
    }
    added
}
