//! What `/metrics` answers (README.md, "Every request").

use std::collections::BTreeMap;
use std::fmt::Write;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{PoisonError, RwLock};
use std::time::Duration;

/// The statuses a request of the shop may end with; another is counted with the last.
const STATUSES: [u16; 20] = [200, 201, 204, 304, 400, 401, 402, 403, 404, 405, 408, 409, 413, 415, 422, 429, 499, 500, 502, 503];

/// The upper ends of the buckets of the histogram, in seconds.
const ENDS: [f64; 11] = [0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 5.0];

#[derive(Default)]
pub struct Counters {
    /// By the name of a route, `GET /cart`, once it was asked.
    requests: RwLock<BTreeMap<String, [AtomicU64; STATUSES.len()]>>,
    /// For each bucket the requests that ended in it and in none before, and after them those longer than the last.
    buckets: [AtomicU64; ENDS.len() + 1],
    nanoseconds: AtomicU64,
}

impl Counters {
    pub fn count(&self, route: &str, status: u16, took: Duration) {
        let at = STATUSES.iter().position(|&known| known == status).unwrap_or(STATUSES.len() - 1);
        let requests = self.requests.read().unwrap_or_else(PoisonError::into_inner);
        if let Some(counts) = requests.get(route) {
            counts[at].fetch_add(1, Relaxed);
        } else {
            drop(requests);
            self.requests.write().unwrap_or_else(PoisonError::into_inner).entry(route.into()).or_default()[at].fetch_add(1, Relaxed);
        }
        let bucket = ENDS.iter().position(|&end| took.as_secs_f64() <= end).unwrap_or(ENDS.len());
        self.buckets[bucket].fetch_add(1, Relaxed);
        self.nanoseconds.fetch_add(took.as_nanos() as u64, Relaxed);
    }

    /// The text Prometheus reads.
    pub fn text(&self) -> String {
        let mut text = String::from("# TYPE shop_requests_total counter\n");
        for (route, counts) in &*self.requests.read().unwrap_or_else(PoisonError::into_inner) {
            for (status, count) in STATUSES.iter().zip(counts) {
                let count = count.load(Relaxed);
                if count > 0 {
                    _ = writeln!(text, "shop_requests_total{{route=\"{route}\",status=\"{status}\"}} {count}");
                }
            }
        }
        text.push_str("# TYPE shop_request_seconds histogram\n");
        let mut total = 0;
        for (end, count) in ENDS.iter().zip(&self.buckets) {
            total += count.load(Relaxed);
            _ = writeln!(text, "shop_request_seconds_bucket{{le=\"{end}\"}} {total}");
        }
        total += self.buckets[ENDS.len()].load(Relaxed);
        let seconds = Duration::from_nanos(self.nanoseconds.load(Relaxed)).as_secs_f64();
        _ = writeln!(text, "shop_request_seconds_bucket{{le=\"+Inf\"}} {total}\nshop_request_seconds_sum {seconds}\nshop_request_seconds_count {total}");
        text
    }
}
