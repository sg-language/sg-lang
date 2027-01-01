//! The hash tables of the compiler (choice 4622): their keys are names and places of the program
//! being compiled, looked up hundreds of thousands of times in one build, so they are hashed with
//! a few multiplications in place of the standard library's hash, which is made to stand against
//! keys chosen by an attacker. A table whose keys come from outside while a program runs, such as
//! the `HashMap` of the interpreter, is not one of these.

use std::hash::{BuildHasherDefault, Hasher};

pub type HashMap<K, V> = std::collections::HashMap<K, V, BuildHasherDefault<Quick>>;
pub type HashSet<T> = std::collections::HashSet<T, BuildHasherDefault<Quick>>;

/// Eight bytes at a time, each mixed in by a turn, an exclusive or and a multiplication.
#[derive(Default, Clone, Copy)]
pub struct Quick(u64);

impl Quick {
    fn add(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        let (parts, rest) = bytes.as_chunks::<8>();
        for part in parts {
            self.add(u64::from_le_bytes(*part));
        }
        if !rest.is_empty() {
            let mut last = [0u8; 8];
            last[..rest.len()].copy_from_slice(rest);
            self.add(u64::from_le_bytes(last));
        }
    }
    fn write_u8(&mut self, n: u8) {
        self.add(u64::from(n));
    }
    fn write_u32(&mut self, n: u32) {
        self.add(u64::from(n));
    }
    fn write_u64(&mut self, n: u64) {
        self.add(n);
    }
    fn write_usize(&mut self, n: usize) {
        self.add(n as u64);
    }
    /// The table takes its place from the low bits, which a multiplication leaves the weakest, and
    /// tells the keys of a place apart by the highest seven: a turn puts strong bits in both.
    fn finish(&self) -> u64 {
        self.0.rotate_left(20)
    }
}

/// What tells one text from another: the same in every run and on every machine, since files of the cache hold it and the units
/// of a program end by it.
pub fn sum(bytes: &[u8]) -> u64 {
    let mut state = Quick::default();
    state.write(bytes);
    if bytes.len().is_multiple_of(8) {
        state.add(0);
    }
    state.0 ^ (state.0 >> 29)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::Hash;

    fn hash(value: impl Hash) -> u64 {
        let mut state = Quick::default();
        value.hash(&mut state);
        state.finish()
    }

    /// Names that differ in one letter, in their length or in the last bytes, and numbers in a
    /// row, spread over the places of a table as chance would spread them.
    #[test]
    fn names_and_numbers_spread_over_a_table() {
        const PLACES: u64 = 1 << 12;
        let names: Vec<u64> = (0..PLACES).map(|n| hash(format!("std.collections.item{n}"))).collect();
        let numbers: Vec<u64> = (0..PLACES as usize).map(hash).collect();
        let places: Vec<u64> = (0..PLACES as usize).map(|n| hash((n * 8, n * 8 + 5))).collect();
        for (what, hashes) in [("names", names), ("numbers", numbers), ("places", places)] {
            let taken: std::collections::BTreeSet<u64> = hashes.iter().map(|hash| hash % PLACES).collect();
            // Chance leaves 37% of the places empty.
            assert!(taken.len() as u64 > PLACES / 2, "{what}: {} of {PLACES} places taken", taken.len());
            let told: std::collections::BTreeSet<u64> = hashes.iter().map(|hash| hash >> 57).collect();
            assert!(told.len() > 100, "{what}: {} of 128 marks used", told.len());
        }
        let short: std::collections::BTreeSet<u64> = ["", "a", "b", "ab", "ba", "abcdefgh", "abcdefg", "abcdefghi"].into_iter().map(hash).collect();
        assert_eq!(short.len(), 8);
    }
}
