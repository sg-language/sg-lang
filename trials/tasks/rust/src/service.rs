// A service asked at a steady rate, as ../../sg/service.sg says. A long computation goes to a thread that may be held,
// as Tokio's documentation asks.

use crate::draw::{below, key_of};
use crate::locks::Mutex;
use crate::sharing::{SESSIONS, many_sessions};
use crate::starting::computed;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{self, Sender};
use tokio::time::{sleep, timeout};

const LONG_STEPS: i64 = 1_500_000;
const SHORT_STEPS: i64 = 60_000;

type Sessions = Mutex<crate::collections::HashMap<i64, crate::sharing::Session>>;

struct Answered {
    value: i64,
    took: Duration,
}

async fn answers_one(place: i64, long: bool, due: Instant, sessions: Arc<Sessions>, answered: Sender<Answered>) {
    let key = key_of(below(place, SESSIONS));
    let mut value = {
        let mut sessions = sessions.lock();
        let session = sessions.get_mut(&key).unwrap();
        session.asked += 1;
        session.user
    };
    if timeout(Duration::from_secs(1), sleep(Duration::from_millis(1))).await.is_err() {
        value = -1;
    }
    if !long {
        value += computed(place, SHORT_STEPS);
    } else if place % 10 == 0 {
        value += tokio::task::spawn_blocking(move || computed(place, LONG_STEPS)).await.unwrap();
    }
    answered.send(Answered { value, took: due.elapsed() }).await.unwrap_or_default();
}

async fn asks_steadily(rate: i64, count: i64, long: bool, answered: Sender<Answered>) {
    let sessions = Arc::new(Mutex::new(many_sessions()));
    let start = Instant::now();
    let due = |place: i64| place * 1_000_000_000 / rate;
    let mut asked = 0;
    while asked < count {
        let gone = start.elapsed().as_nanos() as i64;
        while asked < count && due(asked) <= gone {
            let moment = start + Duration::from_nanos(due(asked) as u64);
            tokio::spawn(answers_one(asked, long, moment, Arc::clone(&sessions), answered.clone()));
            asked += 1;
        }
        sleep(Duration::from_millis(1)).await;
    }
}

pub async fn service(rate: i64, count: i64, long: bool) {
    let (answered, mut given) = mpsc::channel(1000);
    tokio::spawn(asks_steadily(rate, count, long, answered));
    let mut sum = 0;
    let mut took = Vec::new();
    while let Some(one) = given.recv().await {
        sum += one.value;
        took.push(one.took.as_micros());
    }
    took.sort_unstable();
    println!("{} answers, {sum}", took.len());
    let last = took.len() - 1;
    let (middle, slow, slower, most) = (took[last / 2], took[last * 99 / 100], took[last * 999 / 1000], took[last]);
    eprintln!("microseconds: middle {middle}, 99% {slow}, 99.9% {slower}, most {most}");
}
