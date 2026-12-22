// `process` in Rust, on `std::process` and, for `many`, on `tokio::process` (choices 4042 to 4045,
// 4047). See ../sg/process.sg for what it prints.

use std::error::Error;
use std::io::{Read, Write};
use std::process::{Command, ExitStatus, Stdio, exit};
use std::thread;

const USAGE: &str = "usage: process run COUNT | output COUNT | many COUNT TASKS | read MEGABYTES | pipe MEGABYTES";

type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

fn good(name: &str, status: ExitStatus) -> Outcome<()> {
    if status.success() { Ok(()) } else { Err(format!("{name}: {status}").into()) }
}

fn run(count: usize) -> Outcome<()> {
    for _ in 0..count {
        good("true", Command::new("true").status()?)?;
    }
    println!("runs {count}");
    Ok(())
}

fn output(count: usize) -> Outcome<()> {
    let mut bytes = 0;
    for i in 0..count {
        let echo = Command::new("echo").arg(format!("line {i}")).output()?;
        good("echo", echo.status)?;
        bytes += String::from_utf8(echo.stdout)?.len();
    }
    println!("runs {count}\nbytes {bytes}");
    Ok(())
}

async fn many(count: usize, tasks: usize) -> Outcome<()> {
    let mut running = tokio::task::JoinSet::new();
    for first in 0..tasks {
        running.spawn(async move {
            let mut bytes = 0;
            for i in (first..count).step_by(tasks) {
                let echo = tokio::process::Command::new("echo").arg(format!("line {i}")).output().await?;
                good("echo", echo.status)?;
                bytes += String::from_utf8(echo.stdout)?.len();
            }
            Outcome::Ok(bytes)
        });
    }
    let mut bytes = 0;
    while let Some(done) = running.join_next().await {
        bytes += done??;
    }
    println!("runs {count}\nbytes {bytes}");
    Ok(())
}

fn read_all(mut from: impl Read) -> Outcome<usize> {
    let mut buffer = vec![0u8; 65536];
    let mut bytes = 0;
    loop {
        match from.read(&mut buffer)? {
            0 => return Ok(bytes),
            n => bytes += n,
        }
    }
}

fn read(megabytes: usize) -> Outcome<()> {
    let mut head = Command::new("head")
        .args(["-c", &(megabytes * 1048576).to_string(), "/dev/zero"])
        .stdout(Stdio::piped())
        .spawn()?;
    let bytes = read_all(head.stdout.take().expect("asked for"))?;
    good("head", head.wait()?)?;
    println!("bytes {bytes}");
    Ok(())
}

fn pipe(megabytes: usize) -> Outcome<()> {
    let mut cat = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    let mut input = cat.stdin.take().expect("asked for");
    let feeding = thread::spawn(move || {
        let buffer = [7u8; 65536];
        (0..megabytes * 16).try_for_each(|_| input.write_all(&buffer))
    });
    let bytes = read_all(cat.stdout.take().expect("asked for"))?;
    feeding.join().expect("the thread ended")?;
    good("cat", cat.wait()?)?;
    println!("bytes {bytes}");
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let count = words.get(1).and_then(|w| w.parse::<usize>().ok());
    let result = match (&words[..], count) {
        (["run", _], Some(count)) => run(count),
        (["output", _], Some(count)) => output(count),
        (["read", _], Some(megabytes)) => read(megabytes),
        (["pipe", _], Some(megabytes)) => pipe(megabytes),
        (["many", _, tasks], Some(count)) if tasks.parse::<usize>().is_ok_and(|t| t > 0) => {
            tokio::runtime::Runtime::new().expect("a runtime").block_on(many(count, tasks.parse().unwrap()))
        }
        _ => {
            eprintln!("{USAGE}");
            exit(2);
        }
    };
    if let Err(e) = result {
        eprintln!("process: {e}");
        exit(1);
    }
}
