//! `Regex` of `std.regex`, on any pattern and text (choice 1468), in the interpreter:
//! `programs/regex.sg` says what is run. Each input ends with a result or a `RegexError`, never a
//! panic of SG or of Rust, a hang or a stack run out.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| sg_fuzz::tried(data, sg_fuzz::regex));
