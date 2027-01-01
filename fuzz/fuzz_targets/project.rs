//! `sg.project` and `sg.lock` on any text (choice 2678): a package fetched brings its own
//! `sg.project`, read before it is trusted, and a lock may be written by anyone. Each ends with
//! what it says or a message, never a panic, a hang or a stack run out; a lock read is written
//! again as `sg lock` writes it, and that text reads back as the same lines.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| sg_fuzz::tried(data, sg_fuzz::project));
