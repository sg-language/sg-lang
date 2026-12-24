//! What is secret from the random bytes of the system, asked for each time.

use rand::rand_core::UnwrapErr;
use rand::rngs::SysRng;
use rand::{Rng, RngExt};

pub fn fill(bytes: &mut [u8]) {
    UnwrapErr(SysRng).fill_bytes(bytes);
}

pub fn below(high: i32) -> i32 {
    UnwrapErr(SysRng).random_range(0..high)
}

pub fn below_long(high: i64) -> i64 {
    UnwrapErr(SysRng).random_range(0..high)
}
