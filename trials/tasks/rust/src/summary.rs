// The log of `core summary` (../../../core/rust/src/summary.rs), told in the same words by every processor together:
// pieces of four megabytes that end where a line does are read one after another, and the threads of `rayon` take
// them, count their lines into maps of their own, and put the maps together at the end.

use crate::collections::HashMap;
use rayon::iter::{ParallelBridge, ParallelIterator};
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Read, Write};

const PIECE_BYTES: usize = 4 << 20;

#[derive(Default)]
struct PathTimes {
    total: i64,
    times: Vec<i32>,
}

struct PathRow {
    path: Box<str>,
    count: usize,
    total: i64,
    middle: i32,
    slow: i32,
}

struct LogLine<'line> {
    user: &'line str,
    path: &'line str,
    milliseconds: i32,
}

// `2026-11-20T08:14:03Z WARN  ada7@example.com GET /api/items/4417 in 312 ms: slow cache`; `None` for a
// line that is not one.
fn read_log_line(line: &str) -> Option<LogLine<'_>> {
    let mut parts = line.split_ascii_whitespace();
    let user = parts.nth(2)?;
    let path = parts.nth(1)?;
    let milliseconds = parts.nth(1)?.parse().ok()?;
    Some(LogLine { user, path, milliseconds })
}

#[derive(Default)]
struct Counts {
    paths: HashMap<Box<str>, PathTimes>,
    users: HashMap<Box<str>, i64>,
    lines: i64,
    wrong: i64,
}

impl Counts {
    // Counts the lines of a piece too.
    fn with_piece(mut self, piece: &[u8]) -> io::Result<Self> {
        let text = std::str::from_utf8(piece).map_err(|cause| io::Error::new(io::ErrorKind::InvalidData, cause))?;
        for line in text.lines() {
            self.lines += 1;
            let Some(LogLine { user, path, milliseconds }) = read_log_line(line) else {
                self.wrong += 1;
                continue;
            };
            // Looked up by the text of the line, which is copied only for a path not met before.
            if let Some(path) = self.paths.get_mut(path) {
                path.total += i64::from(milliseconds);
                path.times.push(milliseconds);
            } else {
                let first = PathTimes { total: i64::from(milliseconds), times: vec![milliseconds] };
                self.paths.insert(path.into(), first);
            }
            if let Some(count) = self.users.get_mut(user) {
                *count += 1;
            } else {
                self.users.insert(user.into(), 1);
            }
        }
        Ok(self)
    }

    // Both together.
    fn with(mut self, other: Self) -> Self {
        self.lines += other.lines;
        self.wrong += other.wrong;
        for (path, mut more) in other.paths {
            let path = self.paths.entry(path).or_default();
            path.total += more.total;
            path.times.append(&mut more.times);
        }
        for (user, more) in other.users {
            *self.users.entry(user).or_default() += more;
        }
        self
    }
}

// The next piece of a file, that ends where a line does; `None` at its end.
fn next_piece(reader: &mut BufReader<File>) -> io::Result<Option<Vec<u8>>> {
    let mut piece = Vec::with_capacity(PIECE_BYTES + 1024);
    if reader.by_ref().take(PIECE_BYTES as u64).read_to_end(&mut piece)? == 0 {
        return Ok(None);
    }
    reader.read_until(b'\n', &mut piece)?;
    Ok(Some(piece))
}

pub fn summary(file: &str) -> io::Result<()> {
    let mut reader = BufReader::with_capacity(256 * 1024, File::open(file)?);
    let Counts { paths, users, lines, wrong } = std::iter::from_fn(|| next_piece(&mut reader).transpose())
        .par_bridge()
        .try_fold(Counts::default, |counts, piece| counts.with_piece(&piece?))
        .try_reduce(Counts::default, |a, b| Ok(a.with(b)))?;

    let mut rows: Vec<PathRow> = paths
        .into_iter()
        .map(|(path, PathTimes { total, mut times })| {
            times.sort_unstable();
            let count = times.len();
            PathRow { path, count, total, middle: times[(count - 1) * 50 / 100], slow: times[(count - 1) * 99 / 100] }
        })
        .collect();
    rows.sort_unstable_by(|a, b| b.total.cmp(&a.total).then_with(|| a.path.cmp(&b.path)));
    let mut names: Vec<(Box<str>, i64)> = users.into_iter().collect();
    names.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut out = BufWriter::with_capacity(256 * 1024, io::stdout().lock());
    writeln!(out, "{lines} lines, {wrong} wrong, {} paths, {} users", rows.len(), names.len())?;
    for PathRow { path, count, total, middle, slow } in &rows {
        writeln!(out, "{path} {count} {total} {middle} {slow}")?;
    }
    for (user, count) in &names {
        writeln!(out, "{user} {count}")?;
    }
    out.flush()
}
