//! Work done ahead of its turn by other threads (choice 4627). One thread, the first, hands out jobs
//! and takes what each gives in the order it wants them; the others do them in the order they were
//! handed out, and the first does those that are not done yet when it asks for them, so that what
//! comes of all this never depends on how many threads there are or on which of them was quicker.

use std::any::Any;
use std::collections::VecDeque;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::Scope;

use crate::quick::HashMap;

/// More threads than this wait for one another more than they help.
const MOST: usize = 8;

/// How many jobs wait for a thread before one more thread is started: a small program is done
/// before a thread would have begun.
const WAITING: usize = 6;

enum Stage<J, D> {
    /// Handed out, and done after another.
    After(J),
    Ready(J),
    Begun,
    Done(D),
    /// It panicked, which is told where the job is asked for.
    Fell(Box<dyn Any + Send>),
    Taken,
}

struct State<J, D> {
    jobs: Vec<Stage<J, D>>,
    ready: VecDeque<usize>,
    /// The jobs to be done after each of these.
    follow: HashMap<usize, Vec<usize>>,
    threads: usize,
    over: bool,
}

pub(crate) struct Ahead<'w, J, D> {
    state: Mutex<State<J, D>>,
    /// Told when a job can begin, and when all is over.
    come: Condvar,
    /// Told when a job is done.
    done: Condvar,
    work: &'w (dyn Fn(J) -> D + Sync),
    /// The threads beside the first.
    most: usize,
    stack: usize,
    /// The jobs are done in another order, for the tests: that of these numbers.
    shuffled: Option<u64>,
}

impl<'w, J: Send, D: Send> Ahead<'w, J, D> {
    /// `threads`: with the first. `work` does a job, on any of them, on a stack of `stack` bytes.
    pub fn new(threads: usize, stack: usize, shuffled: Option<u64>, work: &'w (dyn Fn(J) -> D + Sync)) -> Self {
        let state = State { jobs: Vec::new(), ready: VecDeque::new(), follow: HashMap::default(), threads: 0, over: false };
        Ahead { state: Mutex::new(state), come: Condvar::new(), done: Condvar::new(), work, most: threads.min(MOST) - 1, stack, shuffled }
    }

    fn state(&self) -> MutexGuard<'_, State<J, D>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Hands out a job, to be done once the job `after` is, and gives its number.
    pub fn send<'scope>(&'scope self, scope: &'scope Scope<'scope, '_>, job: J, after: Option<usize>) -> usize {
        let mut state = self.state();
        let number = state.jobs.len();
        match after.filter(|after| matches!(state.jobs[*after], Stage::After(..) | Stage::Ready(_) | Stage::Begun)) {
            Some(after) => {
                state.jobs.push(Stage::After(job));
                state.follow.entry(after).or_default().push(number);
            }
            None => {
                state.jobs.push(Stage::Ready(job));
                state.ready.push_back(number);
            }
        }
        let more = state.threads < self.most && state.ready.len() > WAITING * (state.threads + 1);
        if more {
            state.threads += 1;
        }
        drop(state);
        self.come.notify_one();
        // With no thread to be had the first does all of it.
        if more && crate::interp::spawn_marked(scope, self.stack, || self.help()).is_err() {
            self.state().threads = self.most;
        }
        number
    }

    /// What the job of this number gives, once.
    pub fn take(&self, number: usize) -> D {
        let mut state = self.state();
        loop {
            match &state.jobs[number] {
                Stage::Ready(_) => {
                    let at = state.ready.iter().position(|ready| *ready == number).expect("a job that is ready waits in the line");
                    state.ready.remove(at);
                    state = self.done_here(state, number);
                }
                Stage::Done(_) | Stage::Fell(_) => match std::mem::replace(&mut state.jobs[number], Stage::Taken) {
                    Stage::Done(done) => return done,
                    Stage::Fell(why) => {
                        drop(state);
                        resume_unwind(why);
                    }
                    _ => unreachable!("looked at above"),
                },
                Stage::Taken => unreachable!("a job is asked for once"),
                // Another thread is at it, or at the one before it: something else is done meanwhile.
                Stage::Begun | Stage::After(..) => match self.next(&mut state) {
                    Some(other) => state = self.done_here(state, other),
                    None => state = self.done.wait(state).unwrap_or_else(PoisonError::into_inner),
                },
            }
        }
    }

    /// Takes the next job out of the line.
    fn next(&self, state: &mut State<J, D>) -> Option<usize> {
        match self.shuffled {
            Some(seed) if !state.ready.is_empty() => {
                let turn = (seed ^ state.jobs.len() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 33;
                state.ready.remove(turn as usize % state.ready.len())
            }
            _ => state.ready.pop_front(),
        }
    }

    /// Does a job that is out of the line, with nothing locked meanwhile.
    fn done_here<'s>(&'s self, mut state: MutexGuard<'s, State<J, D>>, number: usize) -> MutexGuard<'s, State<J, D>> {
        let Stage::Ready(job) = std::mem::replace(&mut state.jobs[number], Stage::Begun) else { unreachable!("only a job that is ready is in the line") };
        drop(state);
        let done = catch_unwind(AssertUnwindSafe(|| (self.work)(job)));
        let mut state = self.state();
        state.jobs[number] = match done {
            Ok(done) => Stage::Done(done),
            Err(why) => Stage::Fell(why),
        };
        for at in state.follow.remove(&number).unwrap_or_default() {
            let Stage::After(job) = std::mem::replace(&mut state.jobs[at], Stage::Begun) else { unreachable!("it waits for this one alone") };
            state.jobs[at] = Stage::Ready(job);
            state.ready.push_back(at);
            self.come.notify_one();
        }
        self.done.notify_all();
        state
    }

    fn help(&self) {
        let mut state = self.state();
        while !state.over {
            state = match self.next(&mut state) {
                Some(number) => self.done_here(state, number),
                None => self.come.wait(state).unwrap_or_else(PoisonError::into_inner),
            };
        }
    }

    /// Lets the threads end once each is done with what it is at.
    pub fn end(&self) {
        self.state().over = true;
        self.come.notify_all();
    }
}

/// Ends the threads where this is let go of, a panic of the first thread too: they are waited for.
pub(crate) struct Ending<'a, 'w, J: Send, D: Send>(pub &'a Ahead<'w, J, D>);

impl<J: Send, D: Send> Drop for Ending<'_, '_, J, D> {
    fn drop(&mut self) {
        self.0.end();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is taken is the same whatever the number of threads and the order they work in, a job
    /// handed out after another comes after it, and the first does what the others have not.
    #[test]
    fn what_is_done_ahead_is_taken_in_its_turn() {
        for threads in [1, 2, 4, 8] {
            for shuffled in [None, Some(1), Some(77)] {
                let seen = Mutex::new(vec![false; 400]);
                let work = |(number, after): (usize, Option<usize>)| {
                    assert!(after.is_none_or(|after| seen.lock().unwrap()[after]), "{number} came before {after:?}");
                    std::hint::black_box((0..number * 20).sum::<usize>());
                    seen.lock().unwrap()[number] = true;
                    number * 3
                };
                let ahead = Ahead::new(threads, 1 << 20, shuffled, &work);
                let taken: Vec<usize> = std::thread::scope(|scope| {
                    let _ending = Ending(&ahead);
                    let mut sent = 0;
                    (0..400)
                        .map(|number| {
                            while sent < (number + 40).min(400) {
                                let after = (sent % 3 == 2).then(|| sent - 2);
                                ahead.send(scope, (sent, after), after);
                                sent += 1;
                            }
                            ahead.take(number)
                        })
                        .collect()
                });
                assert_eq!(taken, (0..400).map(|number| number * 3).collect::<Vec<_>>());
            }
        }
    }

    /// A job that panics panics where it is asked for, and nothing waits for ever.
    #[test]
    fn a_job_that_panics_is_told_in_its_turn() {
        let work = |number: usize| if number == 30 { panic!("job {number}") } else { number };
        let ahead = Ahead::new(4, 1 << 20, None, &work);
        let mut taken = 0;
        let fell = catch_unwind(AssertUnwindSafe(|| {
            std::thread::scope(|scope| {
                let _ending = Ending(&ahead);
                (0..60).for_each(|number| _ = ahead.send(scope, number, None));
                (0..60).for_each(|number| taken += usize::from(ahead.take(number) == number));
            });
        }));
        assert_eq!((fell.unwrap_err().downcast_ref::<String>().map(String::as_str), taken), (Some("job 30"), 30));
    }
}
