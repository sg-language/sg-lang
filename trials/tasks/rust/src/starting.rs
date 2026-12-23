// Starting tasks and waiting for them.

use crate::draw::mixed;
use std::pin::Pin;
use tokio::sync::mpsc;
use tokio::task::{JoinHandle, JoinSet};

// A small piece of work: a number from 0 to 1023 for a place.
pub fn small(place: i64) -> i64 {
    (mixed(place as u64) & 1023) as i64
}

// A long one: so many steps, each of which needs the one before.
pub fn computed(place: i64, steps: i64) -> i64 {
    let mut x = place as u64;
    for _ in 0..steps {
        x = mixed(x);
    }
    (x & 1023) as i64
}

// What every task gave, added up once each has ended.
pub async fn added_up(tasks: Vec<JoinHandle<i64>>) -> i64 {
    let mut sum = 0;
    for task in tasks {
        sum += task.await.unwrap();
    }
    sum
}

// `run`: a function given to another task and waited for, one after another.
pub async fn run_each(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for i in 0..count * rounds {
        sum += tokio::spawn(async move { small(i) }).await.unwrap();
    }
    sum
}

// `run-all`: `count` pieces of about a millisecond each, all started at once.
const PIECE_STEPS: i64 = 300_000;

pub async fn run_all(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for round in 0..rounds {
        sum += added_up(
            (0..count).map(|i| tokio::spawn(async move { computed(round * count + i, PIECE_STEPS) })).collect(),
        )
        .await;
    }
    sum
}

// `start-many`: `count` tasks alive at once, each waiting for its item, which come when all have started.
pub async fn start_many(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for _ in 0..rounds {
        let (sends, items) = async_channel::bounded(100);
        let tasks = (0..count)
            .map(|_| {
                let items = items.clone();
                tokio::spawn(async move { small(items.recv().await.unwrap()) })
            })
            .collect();
        for i in 0..count {
            sends.send(i).await.unwrap();
        }
        sum += added_up(tasks).await;
    }
    sum
}

// `tree`: a task starts ten, each of which starts ten, down to `count` leaves, a power of ten (the "skynet" of
// https://github.com/atemerev/skynet, whose own program for Rust is of a library that is no more).
fn tree(first: i64, leaves: i64) -> Pin<Box<dyn Future<Output = i64> + Send>> {
    Box::pin(async move {
        if leaves == 1 {
            return first;
        }
        added_up((0..10).map(|i| tokio::spawn(tree(first + i * (leaves / 10), leaves / 10))).collect()).await
    })
}

pub async fn trees(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for _ in 0..rounds {
        sum += tokio::spawn(tree(0, count)).await.unwrap();
    }
    sum
}

// `call`: an async function that never waits, awaited as part of the task that calls it.
async fn step(x: u64, i: i64) -> u64 {
    x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(i as u64)
}

pub async fn calls(count: i64, rounds: i64) -> i64 {
    let mut x = 1;
    for i in 0..count * rounds {
        x = step(x, i).await;
    }
    (x >> 1) as i64
}

// `group`: `count` tasks, of which a thousand run at once at most, each of which hands on its answer.
const MOST_AT_ONCE: usize = 1000;

pub async fn groups(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for _ in 0..rounds {
        let (answers, mut given) = mpsc::channel(100);
        let asking = tokio::spawn(async move {
            let mut group = JoinSet::new();
            for i in 0..count {
                if group.len() == MOST_AT_ONCE {
                    group.join_next().await;
                }
                let answers = answers.clone();
                group.spawn(async move { answers.send(small(i)).await.unwrap() });
            }
            group.join_all().await;
        });
        while let Some(answer) = given.recv().await {
            sum += answer;
        }
        asking.await.unwrap();
    }
    sum
}

// `when-any`: `count` tasks that end one after another, the first to end taken each time.
pub async fn first_of_all(count: i64, rounds: i64) -> i64 {
    let mut sum = 0;
    for _ in 0..rounds {
        let (sends, items) = async_channel::bounded(1);
        let mut tasks = JoinSet::new();
        for _ in 0..count {
            let items = items.clone();
            tasks.spawn(async move { small(items.recv().await.unwrap()) });
        }
        let feeding = tokio::spawn(async move {
            for i in 0..count {
                sends.send(i).await.unwrap();
            }
        });
        while let Some(got) = tasks.join_next().await {
            sum += got.unwrap();
        }
        feeding.await.unwrap();
    }
    sum
}
