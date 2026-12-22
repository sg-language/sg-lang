// A log told by its paths and its users: how often each path was asked for, how long it took in all, and
// the 50th and 99th percentile of its times; the paths that took the most first, then the users.

use crate::collections::HashMap;
use crate::text::{LineReader, output};
use std::io::{self, Write};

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

pub fn summary(file: &str) -> io::Result<()> {
    let mut paths: HashMap<Box<str>, PathTimes> = HashMap::default();
    let mut users: HashMap<Box<str>, i64> = HashMap::default();
    let (mut lines, mut wrong) = (0i64, 0i64);
    let mut reader = LineReader::open(file)?;
    let mut line = String::new();
    while reader.read(&mut line)? {
        lines += 1;
        let Some(entry) = read_log_line(&line) else {
            wrong += 1;
            continue;
        };
        // Looked up by the text of the line, which is copied only for a path not met before.
        let milliseconds = entry.milliseconds;
        if let Some(path) = paths.get_mut(entry.path) {
            path.total += i64::from(milliseconds);
            path.times.push(milliseconds);
        } else {
            let first = PathTimes { total: i64::from(milliseconds), times: vec![milliseconds] };
            paths.insert(entry.path.into(), first);
        }
        if let Some(count) = users.get_mut(entry.user) {
            *count += 1;
        } else {
            users.insert(entry.user.into(), 1);
        }
    }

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

    let mut out = output();
    writeln!(out, "{lines} lines, {wrong} wrong, {} paths, {} users", rows.len(), names.len())?;
    for PathRow { path, count, total, middle, slow } in &rows {
        writeln!(out, "{path} {count} {total} {middle} {slow}")?;
    }
    for (user, count) in &names {
        writeln!(out, "{user} {count}")?;
    }
    out.flush()
}
