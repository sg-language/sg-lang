//! The decompressors of `std.compression` (choice 1492), on any bytes, in the interpreter:
//! `programs/inflate.sg` says what is run. Each input ends with the bytes or a `CompressError`, never
//! a panic of SG or of Rust, a hang or a stack run out.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| sg_fuzz::tried(data, sg_fuzz::inflate));
