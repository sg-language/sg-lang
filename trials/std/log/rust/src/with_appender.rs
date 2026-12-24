//! All lines from `tracing`, written by the thread of `tracing-appender`: many at once, since it is given a buffer that it
//! empties when no line waits. When nothing is said it leaves lines out if more than 128,000 wait; here it leaves out none.

use std::io::{BufWriter, stderr};
use tracing::level_filters::LevelFilter;
use tracing_appender::non_blocking::{NonBlocking, NonBlockingBuilder, WorkerGuard};
use tracing_subscriber::filter::Targets;
use tracing_subscriber::prelude::*;

pub use tracing::{debug, info};

/// What is held until the last line is written: its end waits for the thread.
pub type End = WorkerGuard;

fn writer() -> (NonBlocking, WorkerGuard) {
    NonBlockingBuilder::default().lossy(false).finish(BufWriter::with_capacity(65536, stderr()))
}

pub fn text() -> End {
    let (writer, end) = writer();
    tracing_subscriber::fmt().with_ansi(false).with_writer(writer).init();
    end
}

pub fn quiet() -> End {
    let (writer, end) = writer();
    let levels = Targets::new().with_default(LevelFilter::DEBUG).with_target("shop.orders", LevelFilter::INFO);
    tracing_subscriber::registry().with(tracing_subscriber::fmt::layer().with_ansi(false).with_writer(writer)).with(levels).init();
    end
}

/// A line of the category `shop.orders`. Its macro looks at the level and the category before it makes what the line says.
pub fn order(number: i64, described: impl Fn() -> String) {
    debug!(target: "shop.orders", "order {number} has {}", described());
}

pub fn json() -> End {
    let (writer, end) = writer();
    tracing_subscriber::fmt().json().with_span_list(false).with_writer(writer).init();
    end
}
