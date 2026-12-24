//! The Adler-32 of `simd-adler32`, which `flate2` brings along when nothing is said (choice 4317).

pub use simd_adler32::Adler32;

pub fn add(sum: &mut Adler32, bytes: &[u8]) {
    sum.write(bytes);
}

pub fn value(sum: &Adler32) -> u32 {
    sum.finish()
}
