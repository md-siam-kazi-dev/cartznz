use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

/// Simple in-memory login attempt limiter for the MVP: at most
/// `MAX_FAILURES` failed attempts per (IP, email) inside `WINDOW`;
/// further attempts get HTTP 429 until the window slides past.
///
/// In-memory means it is per-process and resets on restart — acceptable
/// for a single-instance MVP. Move it to Redis/Mongo before scaling to
/// multiple API instances.
pub const MAX_FAILURES: usize = 10;
pub const WINDOW: Duration = Duration::from_secs(15 * 60);

#[derive(Default)]
pub struct LoginRateLimiter {
    failures: Mutex<HashMap<String, Vec<Instant>>>,
}

impl LoginRateLimiter {
    fn key(ip: &str, email: &str) -> String {
        format!("{ip}:{email}")
    }

    fn prune(entry: &mut Vec<Instant>, now: Instant) {
        entry.retain(|t| now.duration_since(*t) < WINDOW);
    }

    /// True when this (ip, email) pair is currently over the limit.
    pub fn is_limited(&self, ip: &str, email: &str) -> bool {
        let now = Instant::now();
        let mut map = self.failures.lock().expect("rate limiter lock");
        if let Some(entry) = map.get_mut(&Self::key(ip, email)) {
            Self::prune(entry, now);
            return entry.len() >= MAX_FAILURES;
        }
        false
    }

    pub fn record_failure(&self, ip: &str, email: &str) {
        let now = Instant::now();
        let mut map = self.failures.lock().expect("rate limiter lock");
        let entry = map.entry(Self::key(ip, email)).or_default();
        Self::prune(entry, now);
        entry.push(now);
    }

    pub fn record_success(&self, ip: &str, email: &str) {
        let mut map = self.failures.lock().expect("rate limiter lock");
        map.remove(&Self::key(ip, email));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_after_max_failures() {
        let limiter = LoginRateLimiter::default();
        for _ in 0..MAX_FAILURES {
            assert!(!limiter.is_limited("1.2.3.4", "a@example.com"));
            limiter.record_failure("1.2.3.4", "a@example.com");
        }
        assert!(limiter.is_limited("1.2.3.4", "a@example.com"));
        // A different email or IP is unaffected.
        assert!(!limiter.is_limited("1.2.3.4", "b@example.com"));
        assert!(!limiter.is_limited("5.6.7.8", "a@example.com"));
    }

    #[test]
    fn success_clears_failures() {
        let limiter = LoginRateLimiter::default();
        for _ in 0..MAX_FAILURES {
            limiter.record_failure("1.2.3.4", "a@example.com");
        }
        limiter.record_success("1.2.3.4", "a@example.com");
        assert!(!limiter.is_limited("1.2.3.4", "a@example.com"));
    }
}
