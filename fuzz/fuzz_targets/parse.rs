//! The lexer and the parser, on any text: each ends with a tree or a message, never a panic,
//! a hang or a stack run out (choice 1350). Run on a stack as large as the one `sg` gives them.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| sg_fuzz::tried(data, sg_fuzz::parse));
