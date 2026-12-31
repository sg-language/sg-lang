use std::{collections::{HashMap, HashSet}, hint::black_box};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (n, rounds): (i64, i64) = (args[2].parse().unwrap(), args[3].parse().unwrap());
    let mut sum = 0i64;
    match &*args[1] {
        "set" => { let items: HashSet<i64> = (0..n).map(|i| i * 7).collect(); for _ in 0..rounds { let copy = black_box(&items).clone(); if copy.contains(&0) { sum += black_box(&copy).len() as i64; } } }
        "map" => { let items: HashMap<i64, i64> = (0..n).map(|i| (i * 7, i)).collect(); for _ in 0..rounds { let mut copy = black_box(&items).clone(); copy.insert(0, 5); sum += black_box(&copy).len() as i64; } }
        "few" => { let mut items: HashMap<i64, i64> = (0..n * 16).map(|i| (i * 7, i)).collect(); for i in n..n * 16 { items.remove(&(i * 7)); } for _ in 0..rounds { let mut copy = black_box(&items).clone(); copy.insert(0, 5); sum += black_box(&copy).len() as i64; } }
        "place32" => { let items: HashMap<i32, [f64; 4]> = (0..n).map(|i| (i as i32, [i as f64; 4])).collect(); for round in 0..rounds { let mut copy = black_box(&items).clone(); copy.get_mut(&0).unwrap()[1] = (round % 1000) as f64; sum += black_box(&copy).len() as i64; } }
        _ => { let items: HashMap<String, i64> = (0..n).map(|i| (format!("customer {i}"), i)).collect(); for _ in 0..rounds { let mut copy = black_box(&items).clone(); *copy.get_mut("customer 0").unwrap() = 5; sum += black_box(&copy).len() as i64; } }
    }
    println!("{sum}");
}
