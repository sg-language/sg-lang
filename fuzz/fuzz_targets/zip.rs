//! The reader and the writer of zip archives of `std.compression` (choice 1512), on any bytes, in
//! the interpreter: `programs/zip.sg` says what is run. Each input ends with the bytes of its entries
//! or a `ZipError`, never a panic of SG or of Rust, a hang or a stack run out.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| sg_fuzz::tried(data, sg_fuzz::zip));
