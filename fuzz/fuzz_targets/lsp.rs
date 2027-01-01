//! The language server (`sg lsp`) on any bytes an editor could send (choice 2678): the headers of
//! each message, its `Content-Length`, the JSON of its body and the request it makes. It ends with
//! the code of its end, 0 after `shutdown` and `exit`, 1 otherwise, never a panic (on any of its
//! threads), a hang or memory run out. An input whose first byte is even is given as it is; one
//! whose first byte is odd is a message a line, each given its `Content-Length`, so that the
//! fuzzer reaches the requests without writing the length right.
#![no_main]

libfuzzer_sys::fuzz_target!(|data: &[u8]| sg_fuzz::tried(data, sg_fuzz::lsp));
