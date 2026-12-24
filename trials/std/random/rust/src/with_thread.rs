//! What is secret from `rand::rng()`, a ChaCha kept in the thread and seeded by the system, now and then anew (choice 4318).

use rand::{Rng, RngExt};

pub fn fill(bytes: &mut [u8]) {
    rand::rng().fill_bytes(bytes);
}

pub fn below(high: i32) -> i32 {
    rand::rng().random_range(0..high)
}

pub fn below_long(high: i64) -> i64 {
    rand::rng().random_range(0..high)
}
