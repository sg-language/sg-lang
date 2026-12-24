//! Lines of JSON from `tracing-subscriber`, each written by itself, and a token from the random bytes of the system.

use rand::Rng;
use rand::rand_core::UnwrapErr;
use rand::rngs::SysRng;

/// What is held until the last line is written: nothing here.
pub struct End;

pub fn json() -> End {
    tracing_subscriber::fmt().json().with_span_list(false).with_writer(std::io::stderr).init();
    End
}

pub fn fill(token: &mut [u8]) {
    UnwrapErr(SysRng).fill_bytes(token);
}
