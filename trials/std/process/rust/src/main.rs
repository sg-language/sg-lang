// `process` in Rust, on `std::process` and, for `many` and `limit`, on `tokio::process` (choices 4042 to
// 4045, 4047, 4323). See ../sg/process.sg for what it prints.

use std::error::Error;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};
use std::process::{ChildStdin, Command, ExitStatus, Stdio, exit};
use std::time::Duration;
use std::{hint, thread};

const USAGE: &str = "usage: process run COUNT MEGABYTES | output COUNT [FILE] | many COUNT TASKS | read MEGABYTES | lines FILE | pipe MEGABYTES PIECE | pipeline COUNT BYTES | limit COUNT MILLISECONDS SECONDS";

type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

fn good(name: &str, status: ExitStatus) -> Outcome<()> {
    if status.success() { Ok(()) } else { Err(format!("{name}: {status}").into()) }
}

/// What the program writes, as text; its errors stay with this one, which `output` else would read too.
fn text_of(name: &str, command: &mut Command) -> Outcome<String> {
    let done = command.stderr(Stdio::inherit()).output()?;
    good(name, done.status)?;
    Ok(String::from_utf8(done.stdout)?)
}

fn run(count: usize, megabytes: usize) -> Outcome<()> {
    let held = hint::black_box(vec![1u8; megabytes * 1048576]);
    for _ in 0..count {
        good("true", Command::new("true").status()?)?;
    }
    // One byte of each 4 KB is looked at, so that all of it was held until now.
    let pages: usize = held.iter().step_by(4096).map(|byte| *byte as usize).sum();
    println!("runs {count}\npages {pages}");
    Ok(())
}

fn output(count: usize, file: Option<&str>) -> Outcome<()> {
    let mut bytes = 0;
    for i in 0..count {
        bytes += match file {
            Some(file) => text_of("cat", Command::new("cat").arg(file))?.len(),
            None => text_of("echo", Command::new("echo").arg(format!("line {i}")))?.len(),
        };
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
                // `output` of tokio reads the errors too, whatever it is told, so this is what it says to write instead.
                let echo = tokio::process::Command::new("echo")
                    .arg(format!("line {i}"))
                    .stdin(Stdio::null())
                    .stdout(Stdio::piped())
                    .spawn()?
                    .wait_with_output()
                    .await?;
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

fn read_all(from: impl Read, piece: usize) -> Outcome<usize> {
    // Pieces as large as its room go past the buffer.
    let mut from = BufReader::with_capacity(65536, from);
    let mut buffer = vec![0u8; piece];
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
    let bytes = read_all(head.stdout.take().expect("asked for"), 65536)?;
    good("head", head.wait()?)?;
    println!("bytes {bytes}");
    Ok(())
}

fn lines(file: &str) -> Outcome<()> {
    let mut cat = Command::new("cat").arg(file).stdout(Stdio::piped()).spawn()?;
    let mut reader = BufReader::with_capacity(65536, cat.stdout.take().expect("asked for"));
    let (mut lines, mut bytes) = (0u64, 0);
    let mut line = String::with_capacity(256);
    while reader.read_line(&mut line)? > 0 {
        lines += 1;
        bytes += line.strip_suffix('\n').map_or(line.len(), |held| held.strip_suffix('\r').unwrap_or(held).len());
        line.clear();
    }
    good("cat", cat.wait()?)?;
    println!("lines {lines}\nbytes {bytes}");
    Ok(())
}

/// `megabytes` megabytes written to a pipe, `piece` bytes at a time, which is then closed.
fn feed(to: ChildStdin, megabytes: usize, piece: usize) -> std::io::Result<()> {
    let pieces = vec![7u8; piece];
    let mut writer = BufWriter::with_capacity(65536, to);
    for _ in 0..megabytes * 1048576 / piece {
        writer.write_all(&pieces)?;
    }
    writer.flush()
}

fn pipe(megabytes: usize, piece: usize) -> Outcome<()> {
    let mut cat = Command::new("cat").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn()?;
    let input = cat.stdin.take().expect("asked for");
    let feeding = thread::spawn(move || feed(input, megabytes, piece));
    let bytes = read_all(cat.stdout.take().expect("asked for"), piece)?;
    feeding.join().expect("the thread ended")?;
    good("cat", cat.wait()?)?;
    println!("bytes {bytes}");
    Ok(())
}

fn pipeline(count: usize, size: usize) -> Outcome<()> {
    let mut bytes = 0;
    for _ in 0..count {
        let mut head = Command::new("head").args(["-c", &size.to_string(), "/dev/zero"]).stdout(Stdio::piped()).spawn()?;
        let mut cat = Command::new("cat").stdin(head.stdout.take().expect("asked for")).stdout(Stdio::piped()).spawn()?;
        let counted = text_of("wc", Command::new("wc").arg("-c").stdin(cat.stdout.take().expect("asked for")))?;
        good("head", head.wait()?)?;
        good("cat", cat.wait()?)?;
        bytes += counted.trim().parse::<usize>()?;
    }
    println!("runs {count}\nbytes {bytes}");
    Ok(())
}

async fn limit(count: usize, milliseconds: usize, seconds: &str) -> Outcome<()> {
    let (mut done, mut stopped) = (0, 0);
    for _ in 0..count {
        let mut sleep = tokio::process::Command::new("sleep").arg(seconds).spawn()?;
        match tokio::time::timeout(Duration::from_millis(milliseconds as u64), sleep.wait()).await {
            Ok(status) => {
                good("sleep", status?)?;
                done += 1;
            }
            Err(_) => {
                // Stopped, and waited for until it is gone, as the others do.
                sleep.kill().await?;
                stopped += 1;
            }
        }
    }
    println!("done {done}\nstopped {stopped}");
    Ok(())
}

/// The runtime of tokio, with the threads it takes by itself but on macOS, which refuses some of the programs (`EAGAIN`,
/// `ENOMEM`) when more than eight or so are started in the same moment. Four end every time and take no longer.
fn runtime() -> tokio::runtime::Runtime {
    let mut builder = tokio::runtime::Builder::new_multi_thread();
    if cfg!(target_os = "macos") {
        builder.worker_threads(4);
    }
    builder.enable_all().build().expect("a runtime")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    // The number an argument is, if it is one.
    let number = |place: usize| words.get(place).and_then(|word| word.parse::<usize>().ok());
    let some = |place: usize| number(place).filter(|value| *value > 0);
    let result = match (&words[..], number(1), number(2)) {
        (["run", _, _], Some(count), Some(megabytes)) => run(count, megabytes),
        (["output", _], Some(count), _) => output(count, None),
        (["output", _, file], Some(count), _) => output(count, Some(file)),
        (["many", _, _], Some(count), _) if some(2).is_some() => runtime().block_on(many(count, some(2).unwrap())),
        (["read", _], Some(megabytes), _) => read(megabytes),
        (["lines", file], ..) => lines(file),
        (["pipe", _, _], Some(megabytes), _) if some(2).is_some() => pipe(megabytes, some(2).unwrap()),
        (["pipeline", _, _], Some(count), _) if some(2).is_some() => pipeline(count, some(2).unwrap()),
        (["limit", _, _, seconds], Some(count), _) if some(2).is_some() && number(3).is_some() => {
            runtime().block_on(limit(count, some(2).unwrap(), seconds))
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
