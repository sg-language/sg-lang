//! `sg fmt` and its `sg.format` on any text (choice 2678): the input up to its first NUL byte is an
//! `sg.format`, the rest a file of SG; without a NUL the whole is the file, laid out with the
//! defaults. The settings end with what they say and a warning a line that is wrong; the file ends
//! laid out or with the message of the parser, never a panic, a hang or a stack run out. What is
//! laid out keeps its tokens (or `sg fmt` says it made a mistake, which is a finding) and is laid
//! out again as itself, as `tests/fmt.rs` asks of each file of the repository. The names against
//! the naming rule are found as `sg fmt` finds them.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| sg_fuzz::tried(data, sg_fuzz::fmt));
