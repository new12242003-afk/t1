use std::{
    collections::{HashMap, VecDeque},
    sync::Mutex,
    time::{Duration, Instant},
};

/// Above this many callers, idle ones are dropped.
const MAX_KEYS: usize = 10_000;

/// Allows a number of actions per caller in a sliding window. Counts live in this process only.
#[derive(Debug)]
pub(crate) struct RateLimit {
    limit: usize,
    window: Duration,
    hits: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl RateLimit {
    pub(crate) fn new(limit: usize, window: Duration) -> Self {
        Self { limit, window, hits: Mutex::default() }
    }

    /// Counts one action of `key` and tells whether it is allowed.
    pub(crate) fn allow(&self, key: String) -> bool {
        self.allow_at(key, Instant::now())
    }

    fn allow_at(&self, key: String, now: Instant) -> bool {
        // A poisoned lock means a bug in this function; refusing is the safe answer.
        let Ok(mut hits) = self.hits.lock() else { return false };
        let is_recent = |hit: &Instant| now.duration_since(*hit) < self.window;
        if hits.len() >= MAX_KEYS {
            hits.retain(|_, times| times.back().is_some_and(is_recent));
        }
        let times = hits.entry(key).or_default();
        while times.front().is_some_and(|hit| !is_recent(hit)) {
            times.pop_front();
        }
        if times.len() >= self.limit {
            return false;
        }
        times.push_back(now);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_each_caller_within_the_window() {
        let window = Duration::from_secs(60);
        let limit = RateLimit::new(2, window);
        let start = Instant::now();
        assert!(limit.allow_at("a".into(), start));
        assert!(limit.allow_at("a".into(), start));
        assert!(!limit.allow_at("a".into(), start), "third action in the window");
        assert!(limit.allow_at("b".into(), start), "another caller");
        assert!(limit.allow_at("a".into(), start + window), "the window has passed");
    }
}
