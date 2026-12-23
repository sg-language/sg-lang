// Channels between tasks. Tokio's has one receiver; where several receive, `async-channel` is the one people take.

use crate::starting::{added_up, small};
use tokio::sync::mpsc::{self, Receiver, Sender};

pub async fn answers(mut asked: Receiver<i64>, given: Sender<i64>) {
    while let Some(x) = asked.recv().await {
        if given.send(x + 1).await.is_err() {
            return;
        }
    }
}

async fn asks(ask: Sender<i64>, mut given: Receiver<i64>, first: i64, rounds: i64) -> i64 {
    let mut x = first;
    for _ in 0..rounds {
        ask.send(x).await.unwrap();
        x = given.recv().await.unwrap();
    }
    x
}

// `ping-pong`: `count` pairs of tasks, of which one asks the other `rounds` times.
pub async fn ping_pong(count: i64, rounds: i64) -> i64 {
    let asking = (0..count).map(|i| {
        let (ask, asked) = mpsc::channel(1);
        let (give, given) = mpsc::channel(1);
        tokio::spawn(answers(asked, give));
        tokio::spawn(asks(ask, given, i, rounds))
    });
    added_up(asking.collect()).await
}

async fn sends(out: Sender<i64>, from: i64, to: i64) {
    for i in from..to {
        if out.send(i).await.is_err() {
            return;
        }
    }
}

async fn sums(mut numbers: Receiver<i64>) -> i64 {
    let mut sum = 0;
    while let Some(number) = numbers.recv().await {
        sum += number;
    }
    sum
}

// `stream`: one task sends `rounds` numbers to another, through a channel with room for `count`.
pub async fn stream(count: i64, rounds: i64) -> i64 {
    let (out, numbers) = mpsc::channel(count as usize);
    tokio::spawn(sends(out, 0, rounds));
    sums(numbers).await
}

// `many-senders`: `count` tasks send `rounds` numbers each to one.
pub async fn many_senders(count: i64, rounds: i64) -> i64 {
    let (out, numbers) = mpsc::channel(100);
    for i in 0..count {
        tokio::spawn(sends(out.clone(), i * rounds, (i + 1) * rounds));
    }
    drop(out);
    sums(numbers).await
}

// `workers`: one task sends `rounds` jobs, which `count` tasks take from one channel.
pub async fn workers(count: i64, rounds: i64) -> i64 {
    let (out, jobs) = async_channel::bounded(100);
    let tasks = (0..count)
        .map(|_| {
            let jobs = jobs.clone();
            tokio::spawn(async move {
                let mut sum = 0;
                while let Ok(job) = jobs.recv().await {
                    sum += small(job);
                }
                sum
            })
        })
        .collect();
    for i in 0..rounds {
        out.send(i).await.unwrap();
    }
    drop(out);
    added_up(tasks).await
}

// `select`: one task receives from two channels at once, each with room for `count` and a sender of `rounds` numbers.
pub async fn selects(count: i64, rounds: i64) -> i64 {
    let (left_out, mut left) = mpsc::channel(count as usize);
    let (right_out, mut right) = mpsc::channel(count as usize);
    tokio::spawn(sends(left_out, 0, rounds));
    tokio::spawn(sends(right_out, 0, rounds));
    let mut sum = 0;
    loop {
        tokio::select! {
            Some(x) = left.recv() => sum += x,
            Some(x) = right.recv() => sum += 2 * x,
            else => return sum,
        }
    }
}
