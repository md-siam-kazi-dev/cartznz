//! MongoDB-backed rate limiting for the auth surface (security
//! audit H-2). Counters live in the `rate_limits` collection — one
//! document per key — so the budget is shared across backend
//! instances and survives restarts, unlike the previous per-process
//! in-memory map. (Production runs on Vercel's Rust runtime, where
//! per-process state is multiplied by the instance count and reset
//! on every cold start.)
//!
//! Window model: a fixed window anchored at the first hit. Each
//! document carries `count`, `windowStart`, and `expiresAt`
//! (= window start + window length); a TTL index on `expiresAt`
//! reaps dead windows. All mutations are single atomic
//! `find_one_and_update` operations (the same coordination pattern
//! as coupon redemption), so concurrent requests cannot lose counts.
//!
//! Fail policy: **fail-closed on auth routes**. Every operation
//! returns `AppResult`; a store error propagates to the handler,
//! which rejects the attempt with the standard error envelope
//! instead of letting it through uncounted. See
//! docs/security/SECURITY_ARCHITECTURE.md for the full policy table.

use std::time::Duration;

use mongodb::{
    bson::{doc, DateTime, Document},
    options::ReturnDocument,
    Collection, Database,
};

use crate::common::errors::{AppError, AppResult};

/// Login failure policy (unchanged semantics): at most
/// `LOGIN_MAX_FAILURES` failed attempts per (IP, email) inside
/// `LOGIN_WINDOW`; further attempts get HTTP 429 until the window
/// expires. A successful login clears the counter.
pub const LOGIN_MAX_FAILURES: i64 = 10;
pub const LOGIN_WINDOW: Duration = Duration::from_secs(15 * 60);

/// Registration policy: at most 3 requests per minute per IP.
pub const REGISTER_LIMIT: i64 = 3;
pub const REGISTER_WINDOW: Duration = Duration::from_secs(60);

/// Password-reset policy: at most 3 requests per 15 minutes, applied
/// independently per IP and per email on forgot-password, and per IP
/// on reset-password.
pub const RESET_LIMIT: i64 = 3;
pub const RESET_WINDOW: Duration = Duration::from_secs(15 * 60);

/// Outcome of a limiter check or counted hit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitStatus {
    pub limited: bool,
    /// Seconds until the current window expires — the value sent in
    /// the `Retry-After` header when `limited` is true.
    pub retry_after_secs: u64,
}

impl LimitStatus {
    fn of(count: i64, limit: i64, expires_at: DateTime) -> Self {
        Self {
            limited: count > limit,
            retry_after_secs: retry_after(expires_at),
        }
    }
}

fn retry_after(expires_at: DateTime) -> u64 {
    let remaining_ms = expires_at.timestamp_millis() - DateTime::now().timestamp_millis();
    // Ceil to whole seconds, and never report 0 for a live window.
    ((remaining_ms + 999) / 1000).max(1) as u64
}

#[derive(Clone)]
pub struct RateLimiter {
    collection: Collection<Document>,
}

impl RateLimiter {
    pub fn new(db: &Database) -> Self {
        Self {
            collection: db.collection("rate_limits"),
        }
    }

    fn login_key(ip: &str, email: &str) -> String {
        format!("login:{ip}:{email}")
    }

    /// Current (count, expiresAt) for a key's live window, if any.
    async fn current(&self, key: &str) -> AppResult<Option<(i64, DateTime)>> {
        let found = self
            .collection
            .find_one(doc! { "_id": key, "expiresAt": { "$gt": DateTime::now() } })
            .await?;
        Ok(found.map(|doc| {
            (
                count_of(&doc),
                doc.get_datetime("expiresAt")
                    .copied()
                    .unwrap_or_else(|_| DateTime::now()),
            )
        }))
    }

    /// Atomically add one hit to `key`'s window and return the new
    /// (count, expiresAt). Creates the window on first hit and resets
    /// an expired window in place; the insert race between two
    /// concurrent first hits resolves via the duplicate-key retry.
    async fn increment(&self, key: &str, window: Duration) -> AppResult<(i64, DateTime)> {
        let window_ms = window.as_millis() as i64;
        for _ in 0..3 {
            let now = DateTime::now();
            // Live window: one atomic $inc.
            if let Some(doc) = self
                .collection
                .find_one_and_update(
                    doc! { "_id": key, "expiresAt": { "$gt": now } },
                    doc! { "$inc": { "count": 1_i64 } },
                )
                .return_document(ReturnDocument::After)
                .await?
            {
                return Ok((
                    count_of(&doc),
                    doc.get_datetime("expiresAt")
                        .copied()
                        .unwrap_or_else(|_| DateTime::now()),
                ));
            }
            let expires_at = DateTime::from_millis(now.timestamp_millis() + window_ms);
            // Expired window: atomically reset it.
            if let Some(doc) = self
                .collection
                .find_one_and_update(
                    doc! { "_id": key, "expiresAt": { "$lte": now } },
                    doc! {
                        "$set": {
                            "count": 1_i64,
                            "windowStart": now,
                            "expiresAt": expires_at,
                        }
                    },
                )
                .return_document(ReturnDocument::After)
                .await?
            {
                return Ok((1, expires_at_of(&doc, expires_at)));
            }
            // No window yet: insert. A concurrent insert wins the
            // unique `_id`; loop back and take the $inc path.
            match self
                .collection
                .insert_one(doc! {
                    "_id": key,
                    "count": 1_i64,
                    "windowStart": now,
                    "expiresAt": expires_at,
                })
                .await
            {
                Ok(_) => return Ok((1, expires_at)),
                Err(err) if is_duplicate_key(&err) => continue,
                Err(err) => return Err(err.into()),
            }
        }
        Err(AppError::ServiceUnavailable(
            "rate limiter contention; try again".into(),
        ))
    }

    // --- Login failure limiting (per IP + email) ---

    /// True when this (ip, email) pair is currently over the failure
    /// limit. Read-only: checking never creates a window.
    pub async fn login_status(&self, ip: &str, email: &str) -> AppResult<LimitStatus> {
        match self.current(&Self::login_key(ip, email)).await? {
            Some((count, expires_at)) => Ok(LimitStatus {
                limited: count >= LOGIN_MAX_FAILURES,
                retry_after_secs: retry_after(expires_at),
            }),
            None => Ok(LimitStatus {
                limited: false,
                retry_after_secs: 0,
            }),
        }
    }

    pub async fn record_login_failure(&self, ip: &str, email: &str) -> AppResult<()> {
        self.increment(&Self::login_key(ip, email), LOGIN_WINDOW)
            .await?;
        Ok(())
    }

    pub async fn record_login_success(&self, ip: &str, email: &str) -> AppResult<()> {
        self.collection
            .delete_one(doc! { "_id": Self::login_key(ip, email) })
            .await?;
        Ok(())
    }

    // --- Request throttling (per key, fixed allowance) ---

    /// Count one request against the allowance for `scope:subject`
    /// (e.g. scope `register`, subject the client IP). The request
    /// that pushes the count past `limit` — and every later one in
    /// the window — reports `limited`.
    pub async fn throttle(
        &self,
        scope: &str,
        subject: &str,
        limit: i64,
        window: Duration,
    ) -> AppResult<LimitStatus> {
        let key = format!("{scope}:{subject}");
        let (count, expires_at) = self.increment(&key, window).await?;
        Ok(LimitStatus::of(count, limit, expires_at))
    }
}

fn expires_at_of(doc: &Document, fallback: DateTime) -> DateTime {
    doc.get_datetime("expiresAt").copied().unwrap_or(fallback)
}

/// Read the counter tolerantly: MongoDB `$inc` preserves the
/// field's original numeric type, so a window created from an
/// i32 literal can hold an Int32 count.
fn count_of(doc: &Document) -> i64 {
    match doc.get("count") {
        Some(mongodb::bson::Bson::Int64(value)) => *value,
        Some(mongodb::bson::Bson::Int32(value)) => *value as i64,
        _ => 0,
    }
}

fn is_duplicate_key(err: &mongodb::error::Error) -> bool {
    use mongodb::error::{ErrorKind, WriteFailure};
    matches!(
        err.kind.as_ref(),
        ErrorKind::Write(WriteFailure::WriteError(write)) if write.code == 11000
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limit_status_compares_against_limit() {
        let expires = DateTime::from_millis(DateTime::now().timestamp_millis() + 60_000);
        assert!(!LimitStatus::of(3, 3, expires).limited);
        let over = LimitStatus::of(4, 3, expires);
        assert!(over.limited);
        assert!(over.retry_after_secs >= 1 && over.retry_after_secs <= 60);
    }

    /// Store-level tests need a reachable MongoDB (the dev compose
    /// stack, or TEST_MONGODB_URI). They skip cleanly when none is
    /// available so the suite stays green on machines without one —
    /// the same "no database required" spirit as the router tests in
    /// app.rs, inverted: here the database IS the subject.
    async fn test_db() -> Option<Database> {
        let uri = std::env::var("TEST_MONGODB_URI").unwrap_or_else(|_| {
            "mongodb://127.0.0.1:27017/?serverSelectionTimeoutMS=500".to_string()
        });
        let client = mongodb::Client::with_uri_str(uri).await.ok()?;
        let db = client.database(&format!(
            "cartznz_ratelimit_test_{}",
            uuid::Uuid::new_v4().simple()
        ));
        crate::database::ping(&db).await.ok()?;
        Some(db)
    }

    #[tokio::test]
    async fn login_limiter_trips_at_threshold_and_success_clears() {
        let Some(db) = test_db().await else {
            eprintln!("skipping: no MongoDB available for rate limiter store tests");
            return;
        };
        let limiter = RateLimiter::new(&db);
        let (ip, email) = ("203.0.113.9", "victim@example.com");

        assert!(!limiter.login_status(ip, email).await.unwrap().limited);
        for _ in 0..LOGIN_MAX_FAILURES {
            limiter.record_login_failure(ip, email).await.unwrap();
        }
        let status = limiter.login_status(ip, email).await.unwrap();
        assert!(status.limited);
        assert!(status.retry_after_secs >= 1);
        assert!(status.retry_after_secs <= LOGIN_WINDOW.as_secs());

        // A different email or IP is unaffected.
        assert!(
            !limiter
                .login_status(ip, "other@example.com")
                .await
                .unwrap()
                .limited
        );
        assert!(
            !limiter
                .login_status("198.51.100.4", email)
                .await
                .unwrap()
                .limited
        );

        limiter.record_login_success(ip, email).await.unwrap();
        assert!(!limiter.login_status(ip, email).await.unwrap().limited);
    }

    #[tokio::test]
    async fn limiter_state_is_shared_across_instances() {
        // The H-2 regression test: a second limiter instance (a
        // "restarted" or sibling backend process) over the same
        // database must see the first instance's counts — the state
        // lives in Mongo, not in process memory.
        let Some(db) = test_db().await else {
            eprintln!("skipping: no MongoDB available for rate limiter store tests");
            return;
        };
        let first = RateLimiter::new(&db);
        let second = RateLimiter::new(&db);
        let (ip, email) = ("203.0.113.10", "shared@example.com");
        for _ in 0..LOGIN_MAX_FAILURES {
            first.record_login_failure(ip, email).await.unwrap();
        }
        assert!(second.login_status(ip, email).await.unwrap().limited);
    }

    #[tokio::test]
    async fn throttle_trips_after_the_allowance() {
        let Some(db) = test_db().await else {
            eprintln!("skipping: no MongoDB available for rate limiter store tests");
            return;
        };
        let limiter = RateLimiter::new(&db);
        for attempt in 1..=REGISTER_LIMIT {
            let status = limiter
                .throttle("register", "203.0.113.11", REGISTER_LIMIT, REGISTER_WINDOW)
                .await
                .unwrap();
            assert!(!status.limited, "attempt {attempt} must be allowed");
        }
        let status = limiter
            .throttle("register", "203.0.113.11", REGISTER_LIMIT, REGISTER_WINDOW)
            .await
            .unwrap();
        assert!(status.limited);
        assert!(status.retry_after_secs >= 1);
        assert!(status.retry_after_secs <= REGISTER_WINDOW.as_secs());
        // A different subject has its own allowance.
        let other = limiter
            .throttle("register", "203.0.113.12", REGISTER_LIMIT, REGISTER_WINDOW)
            .await
            .unwrap();
        assert!(!other.limited);
    }

    #[tokio::test]
    async fn expired_window_resets_on_next_hit() {
        let Some(db) = test_db().await else {
            eprintln!("skipping: no MongoDB available for rate limiter store tests");
            return;
        };
        let limiter = RateLimiter::new(&db);
        // Seed an expired window directly, already over the limit.
        let past = DateTime::from_millis(DateTime::now().timestamp_millis() - 1_000);
        db.collection::<Document>("rate_limits")
            .insert_one(doc! {
                "_id": "register:203.0.113.13",
                "count": 99,
                "windowStart": past,
                "expiresAt": past,
            })
            .await
            .unwrap();
        let status = limiter
            .throttle("register", "203.0.113.13", REGISTER_LIMIT, REGISTER_WINDOW)
            .await
            .unwrap();
        assert!(!status.limited, "an expired window must reset, not inherit its count");
    }
}
