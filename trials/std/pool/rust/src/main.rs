//! `pool` in Rust: the connections to PostgreSQL that the tasks of a program share (choice 4507). See ../sg/main.sg for what each command
//! does and prints. `with_deadpool.rs` has the pool of `deadpool-postgres`, and `with_sqlx.rs`, built with the feature `sqlx`, that of `sqlx`.
//! Here is what the two share: what is asked, by how many, and the command line.

use std::fmt::Write;
use std::time::{Duration, Instant};
use tokio::task::JoinHandle;

#[cfg(not(feature = "sqlx"))]
mod with_deadpool;
#[cfg(not(feature = "sqlx"))]
use with_deadpool::{Pool, Taken};
#[cfg(feature = "sqlx")]
mod with_sqlx;
#[cfg(feature = "sqlx")]
use with_sqlx::{Pool, Taken};

const USAGE: &str = "usage: pool single DB TIMES | changed DB TIMES | many DB TASKS CONNECTIONS TIMES | transactions DB TASKS CONNECTIONS TIMES | burst DB TASKS CONNECTIONS OUT | leaving DB TASKS CONNECTIONS OUT | rate DB A_SECOND SECONDS CONNECTIONS OUT | slow DB A_SECOND SECONDS CONNECTIONS OUT | idle DB CONNECTIONS | fat DB CONNECTIONS";

pub type Failure = Box<dyn std::error::Error + Send + Sync>;

/// How many rows `numbers` has.
const NUMBERS: i64 = 10_000;
/// How long a task waits for a connection in a burst, and when one in ten gives up in `leaving`.
const IMPATIENT: Duration = Duration::from_secs(1);
const LEAVING: Duration = Duration::from_millis(50);
/// The tasks of a steady rate, as many as a server has clients.
const CLIENTS: i64 = 1000;

pub const SELECT_NUMBER: &str = "select id, number from numbers where id = $1";
pub const SELECT_FOUND: &str = "select number, current_setting('lock_timeout') as setting from numbers where id = $1";
pub const SET_TIMEOUT: &str = "set lock_timeout = 5000";
pub const SELECT_CURRENT: &str = "select number from numbers where id = $1";
pub const TAKE_AWAY: &str = "update numbers set number = number - $1 where id = $2";
pub const ADD_TO: &str = "update numbers set number = number + $1 where id = $2";
pub const SELECT_TWICE: &str = "select $1::bigint * 2";
pub const SLEEP_SHORTLY: &str = "select $1::bigint from pg_sleep(0.005)";
pub const SLEEP_LONG: &str = "select $1::bigint from pg_sleep(0.1)";
pub const SELECT_TEXT: &str = "select body from texts where id = $1";

/// Numbers that look drawn, the same in each language: those of Park and Miller.
struct Drawn(i64);

impl Drawn {
    fn from(seed: i64) -> Drawn {
        Drawn(seed * 7919 + 1)
    }

    /// One from 0 to `most`, without it.
    fn below(&mut self, most: i64) -> i64 {
        self.0 = self.0 * 48271 % 2147483647;
        self.0 % most
    }
}

/// What the tasks give, in their order, or the first error.
async fn all<T>(working: Vec<JoinHandle<Result<T, Failure>>>) -> Result<Vec<T>, Failure> {
    let mut found = Vec::with_capacity(working.len());
    for one in working {
        found.push(one.await??);
    }
    Ok(found)
}

// ---- one task

async fn ask(db: &Pool, seed: i64, times: i64) -> Result<(i64, i64), Failure> {
    let mut drawn = Drawn::from(seed);
    let (mut rows, mut sum) = (0, 0);
    for _ in 0..times {
        let (id, number) = db.number(drawn.below(NUMBERS) as i32 + 1).await?;
        rows += 1;
        sum += id as i64 + number as i64;
    }
    Ok((rows, sum))
}

async fn single(address: &str, times: i64) -> Result<(), Failure> {
    let (rows, sum) = ask(&Pool::open(address, 1, None, false).await?, 1, times).await?;
    println!("rows {rows}\nsum {sum}");
    Ok(())
}

async fn changed(address: &str, times: i64) -> Result<(), Failure> {
    let db = Pool::open(address, 1, None, true).await?;
    let mut drawn = Drawn::from(1);
    let (mut clean, mut sum) = (0, 0);
    for _ in 0..times {
        let mut conn = db.take().await?;
        let (number, setting) = conn.found(drawn.below(NUMBERS) as i32 + 1).await?;
        sum += number as i64;
        clean += (setting == "0") as i64;
        conn.run(SET_TIMEOUT).await?;
    }
    println!("clean {clean}\nsum {sum}");
    Ok(())
}

// ---- many tasks

async fn many(address: &str, tasks: i64, connections: usize, times: i64) -> Result<(), Failure> {
    let db = Pool::open(address, connections, None, false).await?;
    let asking = (1..=tasks).map(|seed| {
        let db = db.clone();
        tokio::spawn(async move { ask(&db, seed, times / tasks).await })
    });
    let (mut rows, mut sum) = (0, 0);
    for one in all(asking.collect()).await? {
        rows += one.0;
        sum += one.1;
    }
    println!("rows {rows}\nsum {sum}");
    Ok(())
}

async fn moves(db: Pool, seed: i64, times: i64) -> Result<u64, Failure> {
    let mut drawn = Drawn::from(seed);
    let mut moved = 0;
    for _ in 0..times {
        let first = drawn.below(NUMBERS - 1) + 1;
        let second = first + 1 + drawn.below(NUMBERS - first);
        let delta = drawn.below(1000);
        // What one number loses another gets, the one with the lower key first, so that no two transactions wait for each other.
        moved += db.moved(first as i32, second as i32, delta as i32).await?;
    }
    Ok(moved)
}

async fn transactions(address: &str, tasks: i64, connections: usize, times: i64) -> Result<(), Failure> {
    let db = Pool::open(address, connections, None, false).await?;
    let moving = (1..=tasks).map(|seed| tokio::spawn(moves(db.clone(), seed, times / tasks)));
    println!("moved {}", all(moving.collect()).await?.iter().sum::<u64>());
    Ok(())
}

// ---- all at once

/// Every connection the pool may have, held at once.
async fn take_all(db: &Pool, connections: usize) -> Result<Vec<Taken>, Failure> {
    let mut held = Vec::new();
    for _ in 0..connections {
        held.push(db.take().await?);
    }
    Ok(held)
}

/// All of them, each asked for an answer of its own; gives how many were right.
async fn every(db: &Pool, connections: usize) -> Result<i64, Failure> {
    let mut right = 0;
    for (n, conn) in take_all(db, connections).await?.iter_mut().enumerate() {
        right += (conn.value(SELECT_TWICE, n as i64).await? == n as i64 * 2) as i64;
    }
    Ok(right)
}

struct Waited {
    asked: Duration,
    done: Duration,
    how: &'static str,
}

async fn wait(db: Pool, start: Instant, n: i64, leaves: bool) -> Result<Waited, Failure> {
    let asked = start.elapsed();
    let taken = if leaves {
        match tokio::time::timeout(LEAVING, db.take_in_time()).await {
            Ok(taken) => taken?,
            Err(_) => return Ok(Waited { asked, done: start.elapsed(), how: "left" }),
        }
    } else {
        db.take_in_time().await?
    };
    let done = start.elapsed();
    let Some(mut conn) = taken else {
        return Ok(Waited { asked, done, how: "late" });
    };
    let answer = conn.value(SLEEP_SHORTLY, n).await?;
    Ok(Waited { asked, done, how: if answer == n { "in" } else { "wrong" } })
}

async fn burst(address: &str, tasks: i64, connections: usize, out: &str, leaving: bool) -> Result<(), Failure> {
    let db = Pool::open(address, connections, Some(IMPATIENT), false).await?;
    // Every connection is open before the first task asks.
    every(&db, connections).await?;
    let start = Instant::now();
    let waiting = (0..tasks).map(|n| tokio::spawn(wait(db.clone(), start, n, leaving && n % 10 == 9)));
    let (mut text, mut wrong) = (String::with_capacity(1_048_576), 0);
    for one in all(waiting.collect()).await? {
        wrong += (one.how == "wrong") as i64;
        writeln!(text, "{} {} {}", one.asked.as_nanos(), one.done.as_nanos(), one.how)?;
    }
    tokio::fs::write(out, text).await?;
    // After it the pool has all it had.
    println!("asked {tasks}\nwrong {wrong}\nafter {}", every(&db, connections).await?);
    Ok(())
}

// ---- a steady rate

/// Every `CLIENTS`th command of the run from `first` on, each at its moment. One that is due while the one before it is under way counts
/// from when it was due; one the task has slept until counts from when the task is awake.
async fn ask_in_time(db: Pool, start: Instant, first: i64, a_second: i64, count: i64, slowly: bool) -> Result<Vec<(u128, bool)>, Failure> {
    let mut drawn = Drawn::from(first + 1);
    let mut took = Vec::new();
    for call in (first..count).step_by(CLIENTS as usize) {
        let mut from = start + Duration::from_nanos((call * 1_000_000_000 / a_second) as u64);
        if from > Instant::now() {
            tokio::time::sleep_until(from.into()).await;
            from = Instant::now();
        }
        let slow = slowly && call % 10 == 9;
        if slow {
            db.value(SLEEP_LONG, call).await?;
        } else {
            db.number(drawn.below(NUMBERS) as i32 + 1).await?;
        }
        took.push((from.elapsed().as_nanos(), slow));
    }
    Ok(took)
}

async fn rate(address: &str, a_second: i64, seconds: i64, connections: usize, out: &str, slowly: bool) -> Result<(), Failure> {
    let db = Pool::open(address, connections, None, false).await?;
    every(&db, connections).await?;
    let start = Instant::now();
    let asking = (0..CLIENTS).map(|first| tokio::spawn(ask_in_time(db.clone(), start, first, a_second, a_second * seconds, slowly)));
    let (mut text, mut calls) = (String::with_capacity(1_048_576), 0);
    for (took, slow) in all(asking.collect()).await?.into_iter().flatten() {
        writeln!(text, "{took}{}", if slow { " slow" } else { "" })?;
        calls += 1;
    }
    tokio::fs::write(out, text).await?;
    println!("calls {calls}");
    Ok(())
}

// ---- connections that wait to be used

async fn idle(address: &str, connections: usize) -> Result<(), Failure> {
    let db = Pool::open(address, connections, None, false).await?;
    println!("right {}\nopen {}", every(&db, connections).await?, db.opened());
    Ok(())
}

async fn fat(address: &str, connections: usize) -> Result<(), Failure> {
    let db = Pool::open(address, connections, None, false).await?;
    let mut bytes = 0;
    for conn in &mut take_all(&db, connections).await? {
        bytes += conn.text(1).await?.len();
    }
    println!("bytes {bytes}\nopen {}", db.opened());
    Ok(())
}

// ---- the command line

fn fail() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn number(text: &str, most: i64) -> i64 {
    match text.parse() {
        Ok(value) if (1..=most).contains(&value) => value,
        _ => fail(),
    }
}

async fn run(args: &[&str]) -> Result<(), Failure> {
    const MOST: i64 = 1_000_000_000;
    let connections = |text| number(text, 1000) as usize;
    match *args {
        ["single", db, times] => single(db, number(times, MOST)).await,
        ["changed", db, times] => changed(db, number(times, MOST)).await,
        ["many", db, tasks, most, times] => many(db, number(tasks, MOST), connections(most), number(times, MOST)).await,
        ["transactions", db, tasks, most, times] => transactions(db, number(tasks, MOST), connections(most), number(times, MOST)).await,
        ["burst", db, tasks, most, out] => burst(db, number(tasks, MOST), connections(most), out, false).await,
        ["leaving", db, tasks, most, out] => burst(db, number(tasks, MOST), connections(most), out, true).await,
        ["rate", db, a_second, seconds, most, out] => rate(db, number(a_second, MOST), number(seconds, 3600), connections(most), out, false).await,
        ["slow", db, a_second, seconds, most, out] => rate(db, number(a_second, MOST), number(seconds, 3600), connections(most), out, true).await,
        ["idle", db, most] => idle(db, connections(most)).await,
        ["fat", db, most] => fat(db, connections(most)).await,
        _ => fail(),
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args.iter().map(String::as_str).collect::<Vec<_>>()).await {
        eprintln!("pool: {e}");
        std::process::exit(1);
    }
}
