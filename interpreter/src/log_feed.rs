//! What the outputs of the log (`Log.sendTo`) keep of its lines, interpreted: what
//! `runtime/log_feed.c` does for compiled code, with the same bounds and the same counts. The
//! interpreter gives a line to every feed as it writes it, and one fiber runs at a time, so a feed
//! is a queue with no lock of its own.

use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use crate::log_line::{left_many, Made};
use crate::net::Done;

/// A line kept: the time it was made, and how many lines it stands for, which is more than one for
/// a line that says how many were left out.
struct Kept {
    ns: i128,
    made: Rc<Made>,
    said: i64,
}

pub struct Feed {
    level: u8,
    capacity: usize,
    most_bytes: i64,
    /// The templates of the lines that say one line, or many, were left out.
    one: usize,
    many: usize,
    waiting: VecDeque<Kept>,
    given: Vec<Kept>,
    /// The lines left out that nothing says yet.
    left: i64,
    stopped: bool,
    /// The fiber that waits: its work, whom to tell, and for how many lines.
    waiter: Option<(u64, Arc<Done>, usize)>,
}

#[derive(Default)]
pub struct Feeds {
    feeds: BTreeMap<i64, Feed>,
    made: i64,
}

impl Feed {
    fn say_left(&mut self, ns: i128) {
        if self.left > 0 {
            let made = Rc::new(left_many(self.left));
            self.waiting.push_back(Kept { ns, made, said: self.left });
            self.left = 0;
        }
    }

    fn holds(&self) -> i64 {
        self.waiting.iter().chain(&self.given).map(|kept| kept.made.size()).sum()
    }

    fn tell(&mut self) {
        if let Some((work, done, _)) = self.waiter.take_if(|(_, _, wants)| self.stopped || self.waiting.len() >= *wants) {
            done.tell(work);
        }
    }

    pub fn stopped(&self) -> bool {
        self.stopped
    }

    pub fn stop(&mut self) {
        self.stopped = true;
        self.tell();
    }

    /// Whether what the fiber waits for is there; else it is told of when it is.
    pub fn ready_or_wait(&mut self, least: usize, work: u64, done: Arc<Done>) -> bool {
        if self.stopped || self.waiting.len() >= least {
            return true;
        }
        self.waiter = Some((work, done, least));
        false
    }

    pub fn forget_waiter(&mut self) {
        self.waiter = None;
    }

    /// Up to `most` of the lines kept become the batch: their texts and numbers, as
    /// `sg_log_feed_take` lays them out, and how many they are.
    pub fn take(&mut self, most: usize, ns: i128) -> (String, Vec<i64>, usize) {
        if self.waiting.len() < most {
            self.say_left(ns);
        }
        let count = self.waiting.len().min(most);
        self.given = self.waiting.drain(..count).collect();
        let (mut texts, mut numbers) = (String::new(), vec![0; count]);
        for (at, kept) in self.given.iter().enumerate() {
            numbers[at] = numbers.len() as i64;
            let own = if kept.said == 1 { self.one } else { self.many };
            kept.made.read(kept.ns, own, &mut texts, &mut numbers);
        }
        (texts, numbers, count)
    }

    pub fn write(&self, index: usize, json: bool, out: &mut String) {
        let kept = &self.given[index];
        kept.made.write_as(kept.ns, json, false, out);
        out.pop();
    }

    pub fn done(&mut self, refused: bool, ns: i128) {
        if refused {
            let made = self.given.iter().map(|kept| kept.said).sum();
            if made > 0 {
                self.waiting.push_front(Kept { ns, made: Rc::new(left_many(made)), said: made });
            }
        }
        self.given.clear();
    }
}

impl Feeds {
    pub fn open(&mut self, level: u8, capacity: usize, most_bytes: i64, one: usize, many: usize) -> i64 {
        self.made += 1;
        let feed = Feed { level, capacity, most_bytes, one, many, waiting: VecDeque::new(), given: Vec::new(), left: 0, stopped: false, waiter: None };
        self.feeds.insert(self.made, feed);
        self.made
    }

    pub fn of(&mut self, id: i64) -> &mut Feed {
        self.feeds.get_mut(&id).expect("a feed lives while its output does")
    }

    pub fn is_empty(&self) -> bool {
        self.feeds.is_empty()
    }

    /// Forgotten between two tests, as each compiled test runs in a process of its own.
    pub fn clear(&mut self) {
        self.feeds.clear();
    }

    /// A line goes to every output that takes its level.
    pub fn line(&mut self, made: &Rc<Made>, ns: i128) {
        for feed in self.feeds.values_mut() {
            if feed.stopped || made.level() < feed.level {
                continue;
            }
            if feed.waiting.len() + feed.given.len() >= feed.capacity || feed.holds() + made.size() > feed.most_bytes {
                feed.left += 1;
                continue;
            }
            feed.say_left(ns);
            feed.waiting.push_back(Kept { ns, made: made.clone(), said: 1 });
            feed.tell();
        }
    }

    /// The feed is let go: how many lines its output never took.
    pub fn close(&mut self, id: i64) -> i64 {
        self.feeds.remove(&id).map_or(0, |feed| feed.left + feed.waiting.iter().chain(&feed.given).map(|kept| kept.said).sum::<i64>())
    }
}
