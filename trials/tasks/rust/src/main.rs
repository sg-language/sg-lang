// `tasks` in Rust: the ordinary operations of Tokio's tasks, channels, the clock and values shared between tasks,
// each alone, and two programs that use them together. What each is and why it is here is in ../README.md;
// ../sg/main.sg lists the commands.
//
// A wrong use is told on the standard error, with exit code 2; a file that cannot be read, with 1.

mod channels;
mod clock;
mod collections;
mod draw;
mod locks;
mod service;
mod sharing;
mod starting;
mod summary;

use std::process::ExitCode;

#[cfg(feature = "fast")]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

// What an operation gives; `None` for a name that is none.
async fn run(operation: String, count: i64, rounds: i64) -> Option<i64> {
    Some(match operation.as_str() {
        "run" => starting::run_each(count, rounds).await,
        "run-all" => starting::run_all(count, rounds).await,
        "start-many" => starting::start_many(count, rounds).await,
        "tree" => starting::trees(count, rounds).await,
        "call" => starting::calls(count, rounds).await,
        "group" => starting::groups(count, rounds).await,
        "when-any" => starting::first_of_all(count, rounds).await,
        "ping-pong" => channels::ping_pong(count, rounds).await,
        "stream" => channels::stream(count, rounds).await,
        "many-senders" => channels::many_senders(count, rounds).await,
        "workers" => channels::workers(count, rounds).await,
        "select" => channels::selects(count, rounds).await,
        "delay-many" => clock::delay_many(count, rounds).await,
        "delay-short" => clock::delay_short(count, rounds).await,
        "timeout" => clock::timeouts(count, rounds).await,
        "cancel" => clock::cancels(count, rounds).await,
        "lock-alone" => sharing::lock_alone(count, rounds),
        "lock-shared" => sharing::lock_shared(count, rounds).await,
        "lock-work" => sharing::lock_work(count, rounds).await,
        "lock-map" => sharing::lock_map(count, rounds).await,
        "atomic-shared" => sharing::atomic_shared(count, rounds).await,
        "lock-when" => sharing::lock_when(count, rounds).await,
        "await-when" => sharing::await_when(count, rounds).await,
        _ => return None,
    })
}

// The work is a task of its own, since what `main` awaits by itself runs on a thread outside Tokio's workers, which
// makes every wait of it slower.
#[tokio::main]
async fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    match words.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["summary", file] => {
            if let Err(cause) = summary::summary(file) {
                eprintln!("tasks: {file}: {cause}");
                return ExitCode::from(1);
            }
            return ExitCode::SUCCESS;
        }
        ["service", rate, seconds, kind @ ("long" | "short")] => {
            if let (Ok(rate @ 1..), Ok(seconds @ 1..)) = (rate.parse::<i64>(), seconds.parse::<i64>()) {
                tokio::spawn(service::service(rate, rate * seconds, kind == "long")).await.unwrap();
                return ExitCode::SUCCESS;
            }
        }
        [operation, count, rounds] => {
            if let (Ok(count @ 1..), Ok(rounds @ 1..)) = (count.parse(), rounds.parse())
                && let Some(answer) = tokio::spawn(run(operation.to_string(), count, rounds)).await.unwrap()
            {
                println!("{answer}");
                return ExitCode::SUCCESS;
            }
        }
        _ => {}
    }
    eprintln!("usage: tasks OPERATION COUNT ROUNDS | summary FILE | service RATE SECONDS long|short");
    ExitCode::from(2)
}
