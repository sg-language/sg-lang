//! Lines of JSON from `tracing-subscriber`, each written by itself.

/// What is held until the last line is written: nothing here.
pub struct End;

pub fn json() -> End {
    tracing_subscriber::fmt().json().with_span_list(false).with_writer(std::io::stderr).init();
    End
}
