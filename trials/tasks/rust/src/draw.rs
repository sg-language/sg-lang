// The numbers the operations work on: SplitMix64 for a place, so that a key can be made again without
// being kept.

pub fn mixed(place: u64) -> u64 {
    let mut bits = place.wrapping_add(0x9E37_79B9_7F4A_7C15);
    bits = (bits ^ (bits >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    bits = (bits ^ (bits >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    bits ^ (bits >> 31)
}

// The key of a place: no two places have the same.
pub fn key_of(place: i64) -> i64 {
    mixed(place as u64) as i64
}

// A number from 0 up to `end`, which is below 2^32, for a place.
pub fn below(place: i64, end: i64) -> i64 {
    ((mixed(place as u64) >> 32).wrapping_mul(end as u64) >> 32) as i64
}
