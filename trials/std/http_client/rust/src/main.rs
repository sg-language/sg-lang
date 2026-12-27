//! `http_client` in Rust, on `reqwest` (choice 4402). See ../sg/http_client.sg for what each command does and prints. One
//! `Client` for the whole run, as its documentation asks for.

use std::error::Error;
use std::fmt::Write as _;
use std::process::exit;
use std::sync::Arc;
use std::time::{Duration, Instant};

use reqwest::header::CONTENT_LENGTH;
use reqwest::multipart::{Form, Part};
use reqwest::{Body, Certificate, Client, ClientBuilder, StatusCode, Url};
use serde::{Deserialize, Serialize};
use tokio::fs::File;
use tokio::io::AsyncWriteExt;
use tokio::sync::Semaphore;
use tokio_util::io::ReaderStream;

const USAGE: &str = "usage: http_client calls URL COUNT | many URL TASKS CALLS MOST | h2 URL TASKS CALLS | json FROM TO TASKS ROUNDS | download URL [OUT] | upload URL FILE | parts URL FOLDER TIMES | limit QUICK SLOW TASKS CALLS | rate URL A_SECOND SECONDS TASKS OUT [CA]";

const LIMIT: Duration = Duration::from_secs(30);
const SHORT_LIMIT: Duration = Duration::from_millis(100);

type Failure = Box<dyn Error + Send + Sync>;

/// No proxy stands between, so none is looked for.
fn builder() -> ClientBuilder {
    Client::builder().no_proxy()
}

/// Runs `one` in `tasks` tasks and gives what each came to, or the first error.
async fn each<T, F>(tasks: usize, one: impl Fn(usize) -> F) -> Result<Vec<T>, Failure>
where
    T: Send + 'static,
    F: Future<Output = Result<T, Failure>> + Send + 'static,
{
    let running: Vec<_> = (0..tasks).map(|first| tokio::spawn(one(first))).collect();
    let mut found = Vec::with_capacity(tasks);
    for task in running {
        found.push(task.await??);
    }
    Ok(found)
}

// ---- calls, many and h2

#[derive(Default)]
struct Counted {
    answers: u64,
    bytes: u64,
    sum: u64,
    cut: u64,
}

impl Counted {
    /// A body that came whole: its last byte says so.
    fn body(&mut self, body: &[u8]) {
        self.answers += 1;
        self.bytes += body.len() as u64;
        self.sum += u64::from(body[body.len() - 1]);
    }

    fn total(all: Vec<Counted>) -> Counted {
        all.into_iter().fold(Counted::default(), |sum, one| Counted {
            answers: sum.answers + one.answers,
            bytes: sum.bytes + one.bytes,
            sum: sum.sum + one.sum,
            cut: sum.cut + one.cut,
        })
    }
}

/// `most` calls at once at most: reqwest has no limit of its own on the connections to a server, and this is what its people take.
async fn ask_all(client: Client, url: Url, tasks: usize, calls: usize, most: Option<usize>) -> Result<Counted, Failure> {
    let places = most.map(|most| Arc::new(Semaphore::new(most)));
    let all = each(tasks, |_| {
        let (client, url, places) = (client.clone(), url.clone(), places.clone());
        async move {
            let mut all = Counted::default();
            for _ in 0..calls {
                let _place = match &places {
                    Some(places) => Some(places.acquire().await?),
                    None => None,
                };
                all.body(&client.get(url.clone()).send().await?.error_for_status()?.bytes().await?);
            }
            Ok(all)
        }
    });
    Ok(Counted::total(all.await?))
}

// ---- json

#[derive(Serialize, Deserialize)]
struct Line {
    sku: String,
    name: String,
    quantity: i32,
    cents: i64,
}

#[derive(Serialize, Deserialize)]
struct Order {
    id: i64,
    customer: String,
    email: String,
    currency: String,
    paid: bool,
    lines: Vec<Line>,
}

#[derive(Default, Deserialize)]
struct Receipt {
    bytes: i64,
    check: i64,
    #[serde(default)]
    parts: i64,
}

#[derive(Default)]
struct Traded {
    orders: i64,
    lines: i64,
    cents: i64,
    missing: i64,
    failed: i64,
    bytes: i64,
    check: i64,
}

async fn order(client: &Client, url: String) -> reqwest::Result<Order> {
    client.get(url).send().await?.error_for_status()?.json().await
}

async fn trade(client: Client, from: String, to: Url, first: usize, tasks: usize, rounds: usize) -> Result<Traded, Failure> {
    let mut all = Traded::default();
    for round in 0..rounds {
        let order = match order(&client, format!("{from}/{}", (first + round * tasks) % 100)).await {
            Ok(order) => order,
            Err(cause) if cause.status() == Some(StatusCode::NOT_FOUND) => {
                all.missing += 1;
                continue;
            }
            Err(cause) if cause.status() == Some(StatusCode::INTERNAL_SERVER_ERROR) => {
                all.failed += 1;
                continue;
            }
            Err(cause) => return Err(cause.into()),
        };
        all.orders += 1;
        all.lines += order.lines.len() as i64;
        all.cents += order.lines.iter().map(|line| line.cents * i64::from(line.quantity)).sum::<i64>();
        let receipt: Receipt = client.post(to.clone()).json(&order).send().await?.error_for_status()?.json().await?;
        all.bytes += receipt.bytes;
        all.check += receipt.check;
    }
    Ok(all)
}

async fn trade_all(from: String, to: Url, tasks: usize, rounds: usize) -> Result<Traded, Failure> {
    let client = builder().build()?;
    let found = each(tasks, |first| trade(client.clone(), from.clone(), to.clone(), first, tasks, rounds)).await?;
    Ok(found.into_iter().fold(Traded::default(), |sum, one| Traded {
        orders: sum.orders + one.orders,
        lines: sum.lines + one.lines,
        cents: sum.cents + one.cents,
        missing: sum.missing + one.missing,
        failed: sum.failed + one.failed,
        bytes: sum.bytes + one.bytes,
        check: sum.check + one.check,
    }))
}

// ---- download, upload and parts

async fn download(url: Url, out: Option<&str>) -> Result<u64, Failure> {
    let mut answer = builder().build()?.get(url).send().await?.error_for_status()?;
    let mut file = match out {
        Some(out) => Some(File::create(out).await?),
        None => None,
    };
    let mut bytes = 0;
    while let Some(piece) = answer.chunk().await? {
        bytes += piece.len() as u64;
        if let Some(file) = &mut file {
            file.write_all(&piece).await?;
        }
    }
    if let Some(file) = &mut file {
        file.flush().await?;
    }
    Ok(bytes)
}

/// A file as a body, read as it is sent, and its size. In pieces of 64 KB: `Body::from(file)` takes 4 KB at a time.
async fn body_of(path: impl AsRef<std::path::Path>) -> Result<(Body, u64), Failure> {
    let file = File::open(path).await?;
    let size = file.metadata().await?.len();
    Ok((Body::wrap_stream(ReaderStream::with_capacity(file, 65536)), size))
}

async fn upload(url: Url, path: &str) -> Result<Receipt, Failure> {
    let (body, size) = body_of(path).await?;
    let request = builder().build()?.post(url).header(CONTENT_LENGTH, size).body(body);
    Ok(request.send().await?.error_for_status()?.json().await?)
}

async fn upload_parts(url: Url, folder: &str, times: usize) -> Result<Receipt, Failure> {
    let client = builder().build()?;
    let mut paths = std::fs::read_dir(folder)?.map(|entry| entry.map(|entry| entry.path())).collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    let mut all = Receipt::default();
    for _ in 0..times {
        let mut form = Form::new();
        for path in &paths {
            let (body, size) = body_of(path).await?;
            let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
            form = form.part("pictures", Part::stream_with_length(body, size).file_name(name).mime_str("image/jpeg")?);
        }
        let one: Receipt = client.post(url.clone()).multipart(form).send().await?.error_for_status()?.json().await?;
        all.bytes += one.bytes;
        all.check += one.check;
        all.parts += one.parts;
    }
    Ok(all)
}

// ---- limit

async fn limit_all(quick: Url, slow: Option<Url>, tasks: usize, calls: usize) -> Result<Counted, Failure> {
    let client = builder().build()?;
    let all = each(tasks, |_| {
        let (client, quick, slow) = (client.clone(), quick.clone(), slow.clone());
        async move {
            let mut all = Counted::default();
            for call in 0..calls {
                if let Some(slow) = &slow
                    && call % 2 == 1
                {
                    match client.get(slow.clone()).timeout(SHORT_LIMIT).send().await {
                        Ok(_) => return Err("an answer came before its time".into()),
                        Err(cause) if cause.is_timeout() => all.cut += 1,
                        Err(cause) => return Err(cause.into()),
                    }
                    continue;
                }
                all.body(&client.get(quick.clone()).timeout(LIMIT).send().await?.error_for_status()?.bytes().await?);
            }
            Ok(all)
        }
    });
    Ok(Counted::total(all.await?))
}

// ---- rate

async fn rate(client: Client, url: Url, a_second: usize, seconds: usize, tasks: usize, out: &str) -> Result<usize, Failure> {
    // The first call opens the connection, or the first of them, and is not counted.
    client.get(url.clone()).send().await?.error_for_status()?.bytes().await?;
    let start = Instant::now();
    let found = each(tasks, |first| {
        let (client, url) = (client.clone(), url.clone());
        async move {
            let mut took = Vec::new();
            for call in (first..a_second * seconds).step_by(tasks) {
                // A call that is due while the one before it is under way counts from when it was due; one the task has slept
                // until counts from when it is awake.
                let mut from = start + Duration::from_nanos((call * 1_000_000_000 / a_second) as u64);
                if from > Instant::now() {
                    tokio::time::sleep_until(from.into()).await;
                    from = Instant::now();
                }
                client.get(url.clone()).send().await?.error_for_status()?.bytes().await?;
                took.push(from.elapsed().as_nanos());
            }
            Ok(took)
        }
    });
    let (mut text, mut calls) = (String::with_capacity(1_048_576), 0);
    for took in found.await?.into_iter().flatten() {
        writeln!(text, "{took}")?;
        calls += 1;
    }
    tokio::fs::write(out, text).await?;
    Ok(calls)
}

// ---- the command line

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2);
}

fn number(text: &str, least: usize, most: usize) -> usize {
    match text.parse() {
        Ok(value) if value >= least && value <= most => value,
        _ => usage(),
    }
}

fn address(text: &str) -> Url {
    text.parse().unwrap_or_else(|cause| {
        eprintln!("http_client: {text}: {cause}");
        exit(2);
    })
}

fn print_counted(all: &Counted) {
    println!("answers {}\nbytes {}\nsum {}", all.answers, all.bytes, all.sum);
}

async fn run(words: &[&str]) -> Result<(), Failure> {
    const MOST: usize = 1_000_000_000;
    match *words {
        ["calls", url, count] => print_counted(&ask_all(builder().build()?, address(url), 1, number(count, 1, MOST), None).await?),
        ["many", url, tasks, calls, most] => {
            let (tasks, calls, most) = (number(tasks, 1, 100_000), number(calls, 1, MOST), number(most, 0, 100_000));
            print_counted(&ask_all(builder().build()?, address(url), tasks, calls, (most > 0).then_some(most)).await?);
        }
        ["h2", url, tasks, calls] => {
            let client = builder().http2_prior_knowledge().build()?;
            // The first call opens the connection, which the others find.
            client.get(address(url)).send().await?.error_for_status()?.bytes().await?;
            print_counted(&ask_all(client, address(url), number(tasks, 1, 100_000), number(calls, 1, MOST), None).await?);
        }
        ["json", from, to, tasks, rounds] => {
            let all = trade_all(from.to_string(), address(to), number(tasks, 1, 10_000), number(rounds, 1, 1_000_000)).await?;
            println!(
                "orders {}\nlines {}\ncents {}\nmissing {}\nfailed {}\nsent {}\ncheck {}",
                all.orders, all.lines, all.cents, all.missing, all.failed, all.bytes, all.check
            );
        }
        ["download", url] => println!("bytes {}", download(address(url), None).await?),
        ["download", url, out] => println!("bytes {}", download(address(url), Some(out)).await?),
        ["upload", url, file] => {
            let receipt = upload(address(url), file).await?;
            println!("bytes {}\ncheck {}", receipt.bytes, receipt.check);
        }
        ["parts", url, folder, times] => {
            let receipt = upload_parts(address(url), folder, number(times, 1, 1_000_000)).await?;
            println!("parts {}\nbytes {}\ncheck {}", receipt.parts, receipt.bytes, receipt.check);
        }
        ["limit", quick, slow, tasks, calls] => {
            let slow = (slow != "-").then(|| address(slow));
            let all = limit_all(address(quick), slow, number(tasks, 1, 10_000), number(calls, 1, MOST)).await?;
            print_counted(&all);
            println!("cut {}", all.cut);
        }
        ["rate", url, a_second, seconds, tasks, out, ref rest @ ..] if rest.len() < 2 => {
            let mut client = builder();
            if let [ca] = rest {
                client = client.tls_certs_only([Certificate::from_pem(&std::fs::read(ca)?)?]);
            }
            let (a_second, seconds, tasks) = (number(a_second, 1, 1_000_000), number(seconds, 1, 3600), number(tasks, 1, 10_000));
            println!("calls {}", rate(client.build()?, address(url), a_second, seconds, tasks, out).await?);
        }
        _ => usage(),
    }
    Ok(())
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    if let Err(cause) = run(&words).await {
        // reqwest says what went wrong in the causes of its error.
        let mut said = cause.to_string();
        let mut below = cause.source();
        while let Some(cause) = below {
            let _ = write!(said, ": {cause}");
            below = cause.source();
        }
        eprintln!("http_client: {said}");
        exit(1);
    }
}
