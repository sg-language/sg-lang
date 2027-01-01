//! What the language server does with a file as it is being written (choices 2516-2520), on any
//! text: the parser reads it to its end whatever is wrong in it, the checker reads the tree of what
//! could be read, telling nothing when the syntax was wrong, and the index of the names is built
//! from what it found. Each ends with the mistakes and an index or none, never a panic, a hang or a
//! stack run out. `sg::examine_reached` runs on the stack `sg` gives.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| sg_fuzz::tried(data, sg_fuzz::examine));
