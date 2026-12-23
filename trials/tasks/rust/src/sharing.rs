// Values several tasks share: under a lock, and atomic.

use crate::collections::HashMap;
use crate::draw::{below, key_of};
use crate::locks::{Condvar, Mutex, RwLock};
use crate::starting::added_up;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

// `lock-alone`: a lock nobody else wants.
pub fn lock_alone(count: i64, rounds: i64) -> i64 {
    let total = Arc::new(Mutex::new(0u64));
    for i in 0..count * rounds {
        let mut total = total.lock();
        *total = total.wrapping_mul(3).wrapping_add(i as u64);
    }
    let total = *total.lock();
    (total >> 1) as i64
}

// `lock-shared`: `count` tasks add `rounds` numbers each to one total.
pub async fn lock_shared(count: i64, rounds: i64) -> i64 {
    let total = Arc::new(Mutex::new(0));
    let tasks = (0..count).map(|i| {
        let total = Arc::clone(&total);
        tokio::spawn(async move {
            for n in i * rounds..(i + 1) * rounds {
                *total.lock() += n & 1023;
            }
            0
        })
    });
    added_up(tasks.collect()).await;
    *total.lock()
}

pub const SESSIONS: i64 = 100_000;

pub struct Session {
    pub user: i64,
    pub asked: i64,
}

pub fn many_sessions() -> HashMap<i64, Session> {
    (0..SESSIONS).map(|user| (key_of(user), Session { user, asked: 0 })).collect()
}

// `lock-map`: `count` tasks look sessions up in one map of 100,000, `rounds` times each; every tenth time one is changed.
pub async fn lock_map(count: i64, rounds: i64) -> i64 {
    let sessions = Arc::new(RwLock::new(many_sessions()));
    let tasks = (0..count).map(|place| {
        let sessions = Arc::clone(&sessions);
        tokio::spawn(async move {
            let mut sum = 0;
            for i in place * rounds..(place + 1) * rounds {
                let key = key_of(below(i, SESSIONS));
                if i % 10 == 0 {
                    sessions.write().get_mut(&key).unwrap().asked += 1;
                } else {
                    sum += sessions.read()[&key].user;
                }
            }
            sum
        })
    });
    let sum = added_up(tasks.collect()).await;
    sum + sessions.read().values().map(|session| session.asked).sum::<i64>()
}

// `atomic-shared`: `count` tasks add to one number `rounds` times each.
pub async fn atomic_shared(count: i64, rounds: i64) -> i64 {
    let total = Arc::new(AtomicI64::new(0));
    let tasks = (0..count).map(|_| {
        let total = Arc::clone(&total);
        tokio::spawn(async move {
            for _ in 0..rounds {
                total.fetch_add(1, Ordering::Relaxed);
            }
            0
        })
    });
    added_up(tasks.collect()).await;
    total.load(Ordering::Relaxed)
}

// `lock-when`: a list with room for `count` under a lock; one thread puts `rounds` numbers in and waits while it is
// full, the other takes them out and waits while it is empty.
#[derive(Default)]
struct Room {
    items: Mutex<Vec<i64>>,
    filled: Condvar,
    emptied: Condvar,
}

pub async fn lock_when(count: i64, rounds: i64) -> i64 {
    let room = Arc::new(Room::default());
    let putting = {
        let room = Arc::clone(&room);
        tokio::task::spawn_blocking(move || {
            for i in 0..rounds {
                room.emptied.lock_while(&room.items, |items| items.len() == count as usize).push(i);
                room.filled.notify_one();
            }
        })
    };
    let taking = tokio::task::spawn_blocking(move || {
        let mut sum = 0;
        for _ in 0..rounds {
            sum += room.filled.lock_while(&room.items, |items| items.is_empty()).pop().unwrap();
            room.emptied.notify_one();
        }
        sum
    });
    putting.await.unwrap();
    taking.await.unwrap()
}
