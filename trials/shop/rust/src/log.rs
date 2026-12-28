//! The log: a line of JSON for each event, into a file that SIGHUP opens again by its name, which is how one is rotated.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use tokio::signal::unix::{SignalKind, signal};
use tracing::Level;

struct Rotating {
    path: PathBuf,
    file: Mutex<File>,
}

impl Rotating {
    fn file(&self) -> MutexGuard<'_, File> {
        self.file.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Write for &Rotating {
    fn write(&mut self, line: &[u8]) -> io::Result<usize> {
        self.file().write(line)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn opened(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

pub fn begin(path: Option<&Path>) -> io::Result<()> {
    let lines = tracing_subscriber::fmt().json().flatten_event(true).with_max_level(Level::INFO);
    let Some(path) = path else {
        lines.with_writer(io::stderr).init();
        return Ok(());
    };
    let log: &Rotating = Box::leak(Box::new(Rotating { path: path.into(), file: Mutex::new(opened(path)?) }));
    lines.with_writer(move || log).init();
    let mut hangups = signal(SignalKind::hangup())?;
    tokio::spawn(async move {
        while hangups.recv().await.is_some() {
            match opened(&log.path) {
                Ok(file) => *log.file() = file,
                Err(e) => eprintln!("shop: SHOP_LOG: {e}"),
            }
        }
    });
    Ok(())
}
