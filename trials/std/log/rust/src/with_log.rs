//! Lines of text from `log` and `env_logger`, given the form of SG's lines, its time to the millisecond, and no colour;
//! lines of JSON from `tracing-subscriber`. Each line is written by itself, by the one who makes it.

use log::{Level, LevelFilter, log_enabled};
use std::io::Write;

pub use log::{debug, info};

/// What is held until the last line is written: nothing here.
pub struct End;

fn builder(level: LevelFilter) -> env_logger::Builder {
    let mut builder = env_logger::Builder::new();
    builder
        .filter_level(level)
        .write_style(env_logger::WriteStyle::Never)
        .format(|buf, record| writeln!(buf, "{} {:<5} {}", buf.timestamp_millis(), record.level(), record.args()));
    builder
}

pub fn text() -> End {
    builder(LevelFilter::Info).init();
    End
}

pub fn quiet() -> End {
    builder(LevelFilter::Debug).filter_module("shop.orders", LevelFilter::Info).init();
    End
}

/// A line of the category `shop.orders`. The macros of `log` look at the level alone before they make what the line says, and
/// `env_logger` at the category after it; `log_enabled!` asks for both, for what takes long to make.
pub fn order(number: i64, described: impl Fn() -> String) {
    if log_enabled!(target: "shop.orders", Level::Debug) {
        debug!(target: "shop.orders", "order {number} has {}", described());
    }
}

pub fn json() -> End {
    tracing_subscriber::fmt().json().with_span_list(false).with_writer(std::io::stderr).init();
    End
}
