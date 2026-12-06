//! CJ Dropshipping API client (API 2.0).
//!
//! All CJ HTTP traffic goes through the `CjClient` trait so the
//! service layer (and its tests) can substitute a fixture-backed
//! mock — no live CJ API key exists yet, and none is needed to build
//! or test this integration.
//!
//! The production implementation, `CjHttpClient`:
//!   * reads the API key from the encrypted credentials document
//!     (see credentials.rs) — there is deliberately no CJ env var;
//!   * exchanges the key for an access token
//!     (POST /authentication/getAccessToken), caches the token pair
//!     on the credentials document, refreshes via
//!     POST /authentication/refreshAccessToken, and re-authenticates
//!     once on a 401;
//!   * serializes calls through a mutex with a 1-second minimum
//!     interval (CJ's basic-account rate limit) — sync is batched,
//!     never per page view;
//!   * sends the token as the `CJ-Access-Token` header and unwraps
//!     CJ's `{code, result, message, data}` envelope, mapping
//!     failures into the standard AppError envelope. Raw CJ payloads
//!     never leave this module: callers get the normalized shapes
//!     from mapping.rs.

use std::{
    future::Future,
    sync::Arc,
    time::{Duration, Instant},
};

use mongodb::bson::DateTime as BsonDateTime;
use serde_json::Value;
use tokio::sync::Mutex;

use crate::common::errors::{AppError, AppResult};

use super::{
    credentials::CjCredentialStore,
    mapping::{self, CjProductDetail, CjSearchItem},
};

pub const CJ_API_BASE: &str = "https://developers.cjdropshipping.com/api2.0/v1";
/// CJ's basic-account limit is ~1 request/second.
const MIN_CALL_INTERVAL: Duration = Duration::from_millis(1000);
/// Refresh the access token when it has less than this much life left.
const TOKEN_REFRESH_MARGIN_MS: i64 = 60_000;

/// The CJ operations the integration needs. Implemented by
/// `CjHttpClient` in production and by fixture mocks in tests.
pub trait CjClient: Send + Sync {
    /// True when an API key is stored (the integration is usable).
    fn configured(&self) -> impl Future<Output = AppResult<bool>> + Send;

    /// Keyword search over CJ's catalog (GET /product/listV2).
    fn search(
        &self,
        query: &str,
        page: u32,
        size: u32,
    ) -> impl Future<Output = AppResult<Vec<CjSearchItem>>> + Send;

    /// Full normalized product detail: description, images, variants
    /// and per-variant stock. `AppError::NotFound` when CJ no longer
    /// has the product.
    fn product_detail(
        &self,
        cj_product_id: &str,
    ) -> impl Future<Output = AppResult<CjProductDetail>> + Send;
}

pub fn not_configured_error() -> AppError {
    AppError::CjNotConfigured(
        "CJ Dropshipping is not connected: an admin must save a CJ API key first".into(),
    )
}

/// Production CJ client backed by the real API.
#[derive(Clone)]
pub struct CjHttpClient {
    http: reqwest::Client,
    store: CjCredentialStore,
    throttle: Arc<Mutex<Option<Instant>>>,
}

impl CjHttpClient {
    pub fn new(store: CjCredentialStore) -> Self {
        Self {
            http: reqwest::Client::new(),
            store,
            throttle: Arc::new(Mutex::new(None)),
        }
    }

    /// Serialize CJ calls and hold the ~1 req/sec pace. The lock is
    /// held across the sleep so concurrent callers queue instead of
    /// bursting.
    async fn throttle(&self) {
        let mut last = self.throttle.lock().await;
        if let Some(previous) = *last {
            let elapsed = previous.elapsed();
            if elapsed < MIN_CALL_INTERVAL {
                tokio::time::sleep(MIN_CALL_INTERVAL - elapsed).await;
            }
        }
        *last = Some(Instant::now());
    }

    /// A valid CJ access token: cached when possible, refreshed when
    /// expiring, freshly exchanged otherwise.
    async fn access_token(&self, force_reauth: bool) -> AppResult<String> {
        let doc = self
            .store
            .load()
            .await?
            .ok_or_else(not_configured_error)?;
        let api_key = self.store.api_key().await?.ok_or_else(not_configured_error)?;
        let now_ms = BsonDateTime::now().timestamp_millis();

        if !force_reauth {
            if let (Some(token), Some(expires)) = (&doc.access_token, doc.access_token_expires_at) {
                if expires.timestamp_millis() > now_ms + TOKEN_REFRESH_MARGIN_MS {
                    return Ok(token.clone());
                }
            }
            // Try the refresh token before a full re-authentication.
            if let (Some(refresh), refresh_exp) = (&doc.refresh_token, doc.refresh_token_expires_at) {
                let refresh_valid = refresh_exp
                    .map(|e| e.timestamp_millis() > now_ms)
                    .unwrap_or(true);
                if refresh_valid {
                    if let Ok(token) = self
                        .token_request("/authentication/refreshAccessToken", "refreshToken", refresh)
                        .await
                    {
                        return Ok(token);
                    }
                    tracing::warn!("CJ token refresh failed; re-authenticating with the API key");
                }
            }
        }

        self.token_request("/authentication/getAccessToken", "apiKey", &api_key)
            .await
    }

    /// One token endpoint call; persists the returned token pair.
    async fn token_request(&self, path: &str, field: &str, value: &str) -> AppResult<String> {
        self.throttle().await;
        let response = self
            .http
            .post(format!("{CJ_API_BASE}{path}"))
            .json(&serde_json::json!({ field: value }))
            .send()
            .await
            .map_err(|e| {
                tracing::warn!("CJ auth request failed: {e}");
                AppError::ServiceUnavailable("CJ Dropshipping request failed".into())
            })?;
        let payload: Value = response.json().await.map_err(|e| {
            tracing::warn!("CJ auth response was unreadable: {e}");
            AppError::ServiceUnavailable("CJ Dropshipping request failed".into())
        })?;
        let data = envelope_data(&payload)?;
        let access_token = data
            .get("accessToken")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                AppError::ServiceUnavailable("CJ did not return an access token".into())
            })?
            .to_string();
        let refresh_token = data
            .get("refreshToken")
            .and_then(Value::as_str)
            .map(str::to_string);
        let access_expires = parse_cj_datetime(data.get("accessTokenExpiryDate"))
            .unwrap_or_else(|| {
                // CJ documents 180-day tokens; cache conservatively
                // for 24h when no expiry is reported, then refresh.
                BsonDateTime::from_millis(
                    BsonDateTime::now().timestamp_millis() + 24 * 60 * 60 * 1000,
                )
            });
        let refresh_expires = parse_cj_datetime(data.get("refreshTokenExpiryDate"));
        self.store
            .save_tokens(access_token.clone(), refresh_token, access_expires, refresh_expires)
            .await?;
        Ok(access_token)
    }

    /// One authenticated GET; on 401 the token is re-exchanged once.
    async fn get_data(&self, path: &str, params: &[(&str, String)]) -> AppResult<Value> {
        for attempt in 0..2 {
            let token = self.access_token(attempt > 0).await?;
            self.throttle().await;
            let response = self
                .http
                .get(format!("{CJ_API_BASE}{path}"))
                .header("CJ-Access-Token", &token)
                .query(params)
                .send()
                .await
                .map_err(|e| {
                    tracing::warn!("CJ request to {path} failed: {e}");
                    AppError::ServiceUnavailable("CJ Dropshipping request failed".into())
                })?;
            if response.status() == reqwest::StatusCode::UNAUTHORIZED && attempt == 0 {
                tracing::warn!("CJ rejected the cached access token; re-authenticating");
                continue;
            }
            if !response.status().is_success() {
                tracing::warn!(
                    "CJ request to {path} returned status {}",
                    response.status()
                );
                return Err(AppError::ServiceUnavailable(
                    "CJ Dropshipping request failed".into(),
                ));
            }
            let payload: Value = response.json().await.map_err(|e| {
                tracing::warn!("CJ response from {path} was unreadable: {e}");
                AppError::ServiceUnavailable("CJ Dropshipping request failed".into())
            })?;
            return envelope_data(&payload);
        }
        Err(AppError::ServiceUnavailable(
            "CJ Dropshipping request failed".into(),
        ))
    }
}

/// Unwrap CJ's `{code, result, message, data}` envelope. `data: null`
/// is how CJ reports a missing entity on the query endpoints, so it
/// maps to NotFound; a non-200 code maps to ServiceUnavailable with
/// CJ's message logged (never leaked raw to clients).
fn envelope_data(payload: &Value) -> AppResult<Value> {
    let code = payload.get("code").and_then(Value::as_i64);
    let success = payload
        .get("success")
        .and_then(Value::as_bool)
        .unwrap_or(code.map(|c| c == 200 || c == 0).unwrap_or(true));
    match payload.get("data") {
        Some(Value::Null) | None => Err(AppError::NotFound(
            "CJ product not found".to_string(),
        )),
        Some(data) if success => Ok(data.clone()),
        Some(_) => {
            let message = payload
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("unknown error");
            tracing::warn!("CJ API error (code {code:?}): {message}");
            Err(AppError::ServiceUnavailable(
                "CJ Dropshipping request failed".into(),
            ))
        }
    }
}

/// CJ returns expiry timestamps as ISO-like strings
/// ("2027-01-01 10:00:00" or RFC 3339). Parse tolerantly; anything
/// unrecognized yields None and the caller falls back to a
/// conservative cache lifetime.
fn parse_cj_datetime(value: Option<&Value>) -> Option<BsonDateTime> {
    let raw = value?.as_str()?.trim();
    if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(raw) {
        return Some(BsonDateTime::from_millis(parsed.timestamp_millis()));
    }
    let normalized = raw.replacen(' ', "T", 1);
    if let Ok(parsed) = chrono::NaiveDateTime::parse_from_str(&normalized, "%Y-%m-%dT%H:%M:%S") {
        return Some(BsonDateTime::from_millis(parsed.and_utc().timestamp_millis()));
    }
    if let Some(ms) = value.and_then(Value::as_i64) {
        return Some(BsonDateTime::from_millis(ms));
    }
    None
}

impl CjClient for CjHttpClient {
    async fn configured(&self) -> AppResult<bool> {
        self.store.is_configured().await
    }

    async fn search(
        &self,
        query: &str,
        page: u32,
        size: u32,
    ) -> AppResult<Vec<CjSearchItem>> {
        let data = self
            .get_data(
                "/product/listV2",
                &[
                    ("keyWord", query.to_string()),
                    ("page", page.to_string()),
                    ("size", size.to_string()),
                ],
            )
            .await?;
        Ok(mapping::search_items(&data))
    }

    async fn product_detail(&self, cj_product_id: &str) -> AppResult<CjProductDetail> {
        let detail = self
            .get_data("/product/query", &[("pid", cj_product_id.to_string())])
            .await?;
        // Variants and stock are best-effort enrichments: a product
        // without variants (or a stock endpoint hiccup) must not fail
        // the whole preview/import.
        let variants = self
            .get_data(
                "/product/variant/query",
                &[("pid", cj_product_id.to_string())],
            )
            .await
            .ok();
        let stock = self
            .get_data(
                "/product/stock/queryByPid",
                &[("pid", cj_product_id.to_string())],
            )
            .await
            .ok();
        mapping::product_detail(&detail, variants.as_ref(), stock.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_unwraps_successful_data() {
        let payload = serde_json::json!({"code": 200, "result": true, "data": {"x": 1}});
        assert_eq!(envelope_data(&payload).unwrap()["x"], 1);
    }

    #[test]
    fn envelope_null_data_is_not_found() {
        let payload = serde_json::json!({"code": 200, "result": true, "data": null});
        assert!(matches!(
            envelope_data(&payload),
            Err(AppError::NotFound(_))
        ));
    }

    #[test]
    fn envelope_error_code_is_service_unavailable() {
        let payload = serde_json::json!({"code": 1600100, "result": false, "message": "offline", "data": {}});
        assert!(matches!(
            envelope_data(&payload),
            Err(AppError::ServiceUnavailable(_))
        ));
    }

    #[test]
    fn cj_datetimes_parse_tolerantly() {
        let rfc = serde_json::json!("2027-01-01T10:00:00Z");
        assert!(parse_cj_datetime(Some(&rfc)).is_some());
        let spaced = serde_json::json!("2027-01-01 10:00:00");
        assert!(parse_cj_datetime(Some(&spaced)).is_some());
        let junk = serde_json::json!("not a date");
        assert!(parse_cj_datetime(Some(&junk)).is_none());
        assert!(parse_cj_datetime(None).is_none());
    }
}
