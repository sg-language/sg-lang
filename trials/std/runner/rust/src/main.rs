//! `runner` in Rust, on `tokio::process` (choice 4325). See ../../sg/runner.sg for what it does and what it prints.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::{ExitCode, ExitStatus, Stdio};
use std::sync::Arc;
use std::time::Duration;

use clap::Parser;
use tokio::process::Command;
use tokio::task::JoinSet;
use tokio::time::timeout;

type Outcome<T> = Result<T, Box<dyn Error + Send + Sync>>;

/// How much of the end of a log is looked at for its last lines.
const TAIL: u64 = 8192;

/// Runs jobs that wait for one another, several at once.
#[derive(Parser)]
#[command(name = "runner")]
struct Options {
    /// Run no more than N at once
    #[arg(short, long, value_name = "N", env = "RUNNER_JOBS", default_value_t = processors(), value_parser = clap::value_parser!(u32).range(1..=1000))]
    jobs: u32,
    /// Stop a job that is not done after SECONDS
    #[arg(short, long, value_name = "SECONDS", default_value_t = 600, value_parser = clap::value_parser!(u64).range(1..=86400))]
    timeout: u64,
    /// Show the last LINES of the log of a job that failed
    #[arg(short = 'l', long, value_name = "LINES", default_value_t = 3, value_parser = clap::value_parser!(u64).range(0..=100))]
    tail: u64,
    /// The jobs, one a line: NAME: NEEDS ; COMMAND
    jobs_file: PathBuf,
    /// The folder the jobs run in and write their logs to
    logs: PathBuf,
}

fn processors() -> u32 {
    std::thread::available_parallelism().map_or(1, |count| count.get() as u32)
}

struct Job {
    name: String,
    needs: Vec<String>,
    words: Vec<String>,
}

/// What became of a job that ran.
enum Ending {
    Passed,
    Failed(ExitStatus),
    Late(u64),
    NotStarted,
}

impl fmt::Display for Ending {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ending::Passed => write!(f, "passed"),
            Ending::Failed(status) => match status.signal() {
                Some(signal) => write!(f, "was stopped by signal {signal}"),
                None => write!(f, "exited with code {}", status.code().unwrap_or(-1)),
            },
            Ending::Late(seconds) => write!(f, "was stopped after {seconds} s"),
            Ending::NotStarted => write!(f, "was not started"),
        }
    }
}

fn jobs_at(path: &Path) -> Outcome<Vec<Job>> {
    let words = |text: &str| text.split_whitespace().map(str::to_string).collect::<Vec<_>>();
    let mut jobs = Vec::new();
    for (number, line) in BufReader::with_capacity(65536, File::open(path)?).lines().enumerate() {
        let line = line?;
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, rest) = line.split_once(':').unwrap_or((&line, ""));
        let (needs, command) = rest.split_once(';').unwrap_or((rest, ""));
        let job = Job { name: name.trim().to_string(), needs: words(needs), words: words(command) };
        // The name is that of a file too.
        if job.name.is_empty() || job.name.contains('/') || job.words.is_empty() {
            return Err(format!("{}, line {}: not `NAME: NEEDS ; COMMAND`", path.display(), number + 1).into());
        }
        jobs.push(job);
    }
    Ok(jobs)
}

/// Whose turn it is: the jobs that come after each one, how many each still waits for, and those that wait for none, in the
/// order they came to.
#[derive(Clone)]
struct Order {
    after: Vec<Vec<usize>>,
    waits: Vec<usize>,
    ready: Vec<usize>,
}

impl Order {
    fn passed(&mut self, place: usize) {
        for &after in &self.after[place] {
            self.waits[after] -= 1;
            if self.waits[after] == 0 {
                self.ready.push(after);
            }
        }
    }
}

fn order_of(jobs: &[Job]) -> Outcome<Order> {
    let mut places = HashMap::with_capacity(jobs.len());
    for (place, job) in jobs.iter().enumerate() {
        if places.insert(job.name.as_str(), place).is_some() {
            return Err(format!("two jobs named {}", job.name).into());
        }
    }
    let mut order = Order { after: vec![Vec::new(); jobs.len()], waits: Vec::with_capacity(jobs.len()), ready: Vec::new() };
    for (place, job) in jobs.iter().enumerate() {
        order.waits.push(job.needs.len());
        if job.needs.is_empty() {
            order.ready.push(place);
        }
        for need in &job.needs {
            let before = *places.get(need.as_str()).ok_or_else(|| format!("{} needs {need}, which is no job", job.name))?;
            order.after[before].push(place);
        }
    }
    // Every job comes to its turn, unless some wait for each other.
    let mut ahead = order.clone();
    let mut next = 0;
    while let Some(&place) = ahead.ready.get(next) {
        ahead.passed(place);
        next += 1;
    }
    match ahead.waits.iter().position(|left| *left > 0) {
        Some(stuck) => Err(format!("{} waits for itself, or for jobs that do", jobs[stuck].name).into()),
        None => Ok(order),
    }
}

fn log_of(logs: &Path, name: &str) -> PathBuf {
    logs.join(format!("{name}.log"))
}

/// Runs a job, and gives how it ended and the bytes of its log.
async fn run(job: &Job, options: &Options) -> io::Result<(Ending, u64)> {
    let mut log = File::create(log_of(&options.logs, &job.name))?;
    let started = Command::new(&job.words[0])
        .args(&job.words[1..])
        .current_dir(&options.logs)
        .env("RUNNER_JOB", &job.name)
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log.try_clone()?)
        .spawn();
    let ending = match started {
        Ok(mut child) => match timeout(Duration::from_secs(options.timeout), child.wait()).await {
            Ok(status) => match status? {
                status if status.success() => Ending::Passed,
                status => Ending::Failed(status),
            },
            Err(_) => {
                // Stopped, and waited for until it is gone, as the others do.
                child.kill().await?;
                Ending::Late(options.timeout)
            }
        },
        Err(_) => {
            writeln!(log, "{} cannot be started", job.words[0])?;
            Ending::NotStarted
        }
    };
    Ok((ending, log.metadata()?.len()))
}

/// Runs them all, and gives how each that ran ended, and the bytes of their logs.
async fn run_all(jobs: &Arc<Vec<Job>>, options: &Arc<Options>, mut order: Order) -> Outcome<(Vec<Option<Ending>>, u64)> {
    let mut endings: Vec<Option<Ending>> = jobs.iter().map(|_| None).collect();
    let mut bytes = 0;
    let mut next = 0;
    let mut running = JoinSet::new();
    loop {
        while running.len() < options.jobs as usize && next < order.ready.len() {
            let (place, jobs, options) = (order.ready[next], Arc::clone(jobs), Arc::clone(options));
            running.spawn(async move { (place, run(&jobs[place], &options).await) });
            next += 1;
        }
        let Some(done) = running.join_next().await else {
            return Ok((endings, bytes));
        };
        let (place, ended) = done?;
        let (ending, size) = ended?;
        bytes += size;
        if matches!(ending, Ending::Passed) {
            order.passed(place);
        }
        endings[place] = Some(ending);
    }
}

/// The last lines of a log, no more than `most`, each behind a `| `.
fn last_lines(path: &Path, most: usize) -> io::Result<String> {
    let mut file = File::open(path)?;
    let start = file.metadata()?.len().saturating_sub(TAIL);
    file.seek(SeekFrom::Start(start))?;
    let mut held = Vec::with_capacity(TAIL as usize);
    file.take(TAIL).read_to_end(&mut held)?;
    // The first line is cut where the look at it does not begin with the file.
    let from = if start == 0 { 0 } else { held.iter().position(|byte| *byte == b'\n').map_or(held.len(), |end| end + 1) };
    let Ok(text) = std::str::from_utf8(&held[from..]) else {
        return Ok("  | not a text\n".to_string());
    };
    let lines: Vec<&str> = text.lines().collect();
    Ok(lines[lines.len().saturating_sub(most)..].iter().map(|line| format!("  | {line}\n")).collect())
}

async fn runner(options: Options) -> Outcome<bool> {
    let jobs = Arc::new(jobs_at(&options.jobs_file)?);
    let order = order_of(&jobs)?;
    fs::create_dir_all(&options.logs)?;
    let options = Arc::new(options);
    let (endings, bytes) = run_all(&jobs, &options, order).await?;
    let (mut passed, mut failed) = (0, 0);
    let mut out = BufWriter::with_capacity(65536, io::stdout().lock());
    for (job, ending) in jobs.iter().zip(&endings) {
        match ending {
            None => {}
            Some(Ending::Passed) => passed += 1,
            Some(ending) => {
                failed += 1;
                write!(out, "{} {ending}\n{}", job.name, last_lines(&log_of(&options.logs, &job.name), options.tail as usize)?)?;
            }
        }
    }
    let count = jobs.len();
    writeln!(out, "jobs {count}, {} at once\npassed {passed}\nfailed {failed}", options.jobs)?;
    writeln!(out, "skipped {}\nbytes {bytes}", count - passed - failed)?;
    out.flush()?;
    Ok(failed == 0)
}

/// The runtime of tokio, with the threads it takes by itself but on macOS, which refuses some of the programs (`EAGAIN`,
/// `ENOMEM`) when more than eight or so are started in the same moment (choice 4324).
fn runtime() -> tokio::runtime::Runtime {
    let mut builder = tokio::runtime::Builder::new_multi_thread();
    if cfg!(target_os = "macos") {
        builder.worker_threads(4);
    }
    builder.enable_all().build().expect("a runtime")
}

fn main() -> ExitCode {
    match runtime().block_on(runner(Options::parse())) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(cause) => {
            eprintln!("runner: {cause}");
            ExitCode::from(1)
        }
    }
}
