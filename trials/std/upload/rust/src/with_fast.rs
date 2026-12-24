//! The same lines written by the thread of `tracing-appender`: many at once, since it is given a buffer that it empties when no
//! line waits. When nothing is said it leaves lines out if more than 128,000 wait; here it leaves out none. A token comes
//! from `rand::rng()`, a ChaCha kept in the thread and seeded by the system, now and then anew.

use rand::Rng;
use std::io::{BufWriter, stderr};
use tracing_appender::non_blocking::{NonBlockingBuilder, WorkerGuard};

#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// What is held until the last line is written: its end waits for the thread.
pub type End = WorkerGuard;

pub fn json() -> End {
    let (writer, end) = NonBlockingBuilder::default().lossy(false).finish(BufWriter::with_capacity(65536, stderr()));
    tracing_subscriber::fmt().json().with_span_list(false).with_writer(writer).init();
    end
}

pub fn fill(token: &mut [u8]) {
    rand::rng().fill_bytes(token);
}
