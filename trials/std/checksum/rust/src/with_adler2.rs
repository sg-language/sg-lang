//! The Adler-32 of `adler2`, which `miniz_oxide` takes when it is given no features.

pub use adler2::Adler32;

pub fn add(sum: &mut Adler32, bytes: &[u8]) {
    sum.write_slice(bytes);
}

pub fn value(sum: &Adler32) -> u32 {
    sum.checksum()
}
