//! All of `sg build` before the C compiler runs, on any text: the parser, the checker, the
//! consts it finds, and the C written from the program (choice 1350). Each ends with C or a
//! message, never a panic, a hang or a stack run out. `sg::emit_c` runs on the stack `sg` gives.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| sg_fuzz::tried(data, sg_fuzz::check));
