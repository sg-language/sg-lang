// The clock: delays, limits of time, and what is cancelled.

use crate::channels::answers;
use crate::starting::{added_up, small};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::{sleep, timeout};
use tokio_util::sync::CancellationToken;

// `delay-many`: `count` tasks that wait two seconds, all at the same time.
pub async fn delay_many(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for _ in 0..rounds {
        let tasks = (0..count).map(|i| {
            tokio::spawn(async move {
                sleep(Duration::from_secs(2)).await;
                small(i)
            })
        });
        sum += added_up(tasks.collect()).await;
    }
    sum
}

// `delay-short`: `count` tasks that each wait a millisecond `rounds` times.
pub async fn delay_short(count: i64, rounds: i64) -> i64 {
    let tasks = (0..count).map(|_| {
        tokio::spawn(async move {
            let mut ticked = 0;
            for _ in 0..rounds {
                sleep(Duration::from_millis(1)).await;
                ticked += 1;
            }
            ticked
        })
    });
    added_up(tasks.collect()).await
}

// `timeout`: `ping-pong`, each answer waited for a second at most, which none takes.
pub async fn timeouts(count: i64, rounds: i64) -> i64 {
    let tasks = (0..count).map(|i| {
        let (ask, asked) = mpsc::channel(1);
        let (give, mut given) = mpsc::channel(1);
        tokio::spawn(answers(asked, give));
        tokio::spawn(async move {
            let mut x = i;
            for _ in 0..rounds {
                ask.send(x).await.unwrap();
                match timeout(Duration::from_secs(1), given.recv()).await {
                    Ok(got) => x = got.unwrap(),
                    Err(_) => return -1,
                }
            }
            x
        })
    });
    added_up(tasks.collect()).await
}

// `cancel`: `count` tasks that would wait an hour, cancelled together.
pub async fn cancels(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for _ in 0..rounds {
        let source = CancellationToken::new();
        let tasks = (0..count)
            .map(|i| {
                let token = source.clone();
                tokio::spawn(async move {
                    match token.run_until_cancelled(sleep(Duration::from_secs(3600))).await {
                        None => small(i),
                        Some(()) => -1,
                    }
                })
            })
            .collect();
        source.cancel();
        sum += added_up(tasks).await;
    }
    sum
}
