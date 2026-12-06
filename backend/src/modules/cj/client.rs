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
//!     once on a 401. Saving a key in the admin UI exchanges it
//!     eagerly (without persisting) so a bad key is rejected before
//!     anything is stored, and replacing/removing a key ends the old
//!     CJ session via POST /authentication/logout, best-effort;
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
    mapping::{
        self, CjBalance, CjCategoryNode, CjCreatedOrder, CjFreightItem,
        CjFreightQuote, CjOrderDetailInfo, CjProductDetail, CjProductStock,
        CjSearchItem, CjVariantStock, CjWarehouse,
    },
};

pub const CJ_API_BASE: &str = "https://developers.cjdropshipping.com/api2.0/v1";
/// CJ rejects order creation when the `Referer` header is a CJ or
/// partner domain (error 1603005); order calls carry the store's
/// own domain instead.
const STORE_REFERER: &str = "https://www.cartznz.com";
/// CJ's basic-account limit is ~1 request/second.
const MIN_CALL_INTERVAL: Duration = Duration::from_millis(1000);
/// Refresh the access token when it has less than this much life left.
const TOKEN_REFRESH_MARGIN_MS: i64 = 60_000;

/// A CJ access/refresh token pair as returned by the token
/// endpoints, with the expiries CJ reported (or the conservative
/// fallback lifetime when it reported none).
#[derive(Debug, Clone)]
pub struct CjTokenPair {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub access_expires_at: BsonDateTime,
    pub refresh_expires_at: Option<BsonDateTime>,
}

/// The CJ operations the integration needs. Implemented by
/// `CjHttpClient` in production and by fixture mocks in tests.
pub trait CjClient: Send + Sync {
    /// True when an API key is stored (the integration is usable).
    fn configured(&self) -> impl Future<Output = AppResult<bool>> + Send;

    /// Exchange a candidate API key for a token pair WITHOUT
    /// persisting anything. Used when an admin saves a key, so the
    /// key is verified (and its first tokens fetched) before it is
    /// stored. A key CJ refuses yields `AppError::Validation`; a CJ
    /// that cannot be reached yields `AppError::ServiceUnavailable`.
    fn exchange_api_key(
        &self,
        api_key: &str,
    ) -> impl Future<Output = AppResult<CjTokenPair>> + Send;

    /// End a CJ session (POST /authentication/logout) for the given
    /// access token. Callers treat this as best-effort: a failure
    /// never blocks the local credential change that prompted it.
    fn logout(
        &self,
        access_token: &str,
    ) -> impl Future<Output = AppResult<()>> + Send;

    /// Keyword search over CJ's catalog (GET /product/listV2),
    /// optionally restricted to one CJ category id (listV2's
    /// `categoryId` parameter).
    fn search(
        &self,
        query: &str,
        page: u32,
        size: u32,
        category_id: Option<&str>,
    ) -> impl Future<Output = AppResult<Vec<CjSearchItem>>> + Send;

    /// Full normalized product detail: description, images, variants
    /// and per-variant stock. `AppError::NotFound` when CJ no longer
    /// has the product.
    fn product_detail(
        &self,
        cj_product_id: &str,
    ) -> impl Future<Output = AppResult<CjProductDetail>> + Send;

    /// CJ's 3-level category tree (GET /product/getCategory).
    fn categories(
        &self,
    ) -> impl Future<Output = AppResult<Vec<CjCategoryNode>>> + Send;

    /// CJ's warehouse list (GET /product/globalWarehouseList).
    fn warehouses(
        &self,
    ) -> impl Future<Output = AppResult<Vec<CjWarehouse>>> + Send;

    /// Per-variant, per-warehouse stock for one CJ product in a
    /// single call (GET /product/stock/getInventoryByPid).
    fn inventory_by_pid(
        &self,
        cj_product_id: &str,
    ) -> impl Future<Output = AppResult<CjProductStock>> + Send;

    /// Per-warehouse stock for one CJ variant
    /// (GET /product/stock/queryByVid).
    fn stock_by_vid(
        &self,
        cj_variant_id: &str,
    ) -> impl Future<Output = AppResult<CjVariantStock>> + Send;

    /// Per-warehouse stock for one CJ variant, looked up by SKU
    /// (GET /product/stock/queryBySku).
    fn stock_by_sku(
        &self,
        sku: &str,
    ) -> impl Future<Output = AppResult<CjVariantStock>> + Send;

    // -- Order fulfillment (Batch B). Every one of these is called
    // only from an admin click; failures carry CJ's own message so
    // the admin sees e.g. an insufficient-balance explanation.

    /// Shipping options for a set of CJ variants to a destination
    /// country (POST /logistic/freightCalculate).
    fn freight_calculate(
        &self,
        start_country_code: &str,
        end_country_code: &str,
        items: &[CjFreightItem],
        zip: Option<&str>,
    ) -> impl Future<Output = AppResult<Vec<CjFreightQuote>>> + Send;

    /// Create a CJ order (POST /shopping/order/createOrderV3). The
    /// payload is built by the fulfillment service (pure and
    /// unit-tested there); this method only sends it.
    fn create_order(
        &self,
        payload: &Value,
    ) -> impl Future<Output = AppResult<CjCreatedOrder>> + Send;

    /// Confirm a created CJ order (PATCH /shopping/confirmOrder).
    fn confirm_order(
        &self,
        cj_order_id: &str,
    ) -> impl Future<Output = AppResult<()>> + Send;

    /// The CJ wallet balance (GET /shopping/pay/getBalance).
    fn get_balance(&self) -> impl Future<Output = AppResult<CjBalance>> + Send;

    /// Pay one CJ order from the wallet balance
    /// (POST /shopping/pay/payBalance). Spends real money — admin
    /// click only, never automatic.
    fn pay_balance(
        &self,
        cj_order_id: &str,
    ) -> impl Future<Output = AppResult<()>> + Send;

    /// One CJ order's current state
    /// (GET /shopping/getOrderDetail).
    fn order_detail(
        &self,
        cj_order_id: &str,
    ) -> impl Future<Output = AppResult<CjOrderDetailInfo>> + Send;

    /// Cancel an unpaid CJ order (POST /shopping/order/cancel).
    fn cancel_order(
        &self,
        cj_order_id: &str,
    ) -> impl Future<Output = AppResult<()>> + Send;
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
    /// Process-lifetime caches: CJ categories and warehouses change
    /// rarely, and every CJ call costs API points — fetch each once.
    categories_cache: Arc<Mutex<Option<Vec<CjCategoryNode>>>>,
    warehouses_cache: Arc<Mutex<Option<Vec<CjWarehouse>>>>,
}

impl CjHttpClient {
    pub fn new(store: CjCredentialStore) -> Self {
        Self {
            http: reqwest::Client::new(),
            store,
            throttle: Arc::new(Mutex::new(None)),
            categories_cache: Arc::new(Mutex::new(None)),
            warehouses_cache: Arc::new(Mutex::new(None)),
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

    /// One POST to a CJ authentication endpoint, throttled, returning
    /// the raw envelope payload. Transport and parse failures are
    /// ServiceUnavailable — CJ answered nothing usable.
    async fn post_token_endpoint(&self, path: &str, field: &str, value: &str) -> AppResult<Value> {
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
        response.json().await.map_err(|e| {
            tracing::warn!("CJ auth response was unreadable: {e}");
            AppError::ServiceUnavailable("CJ Dropshipping request failed".into())
        })
    }

    /// One token endpoint call; persists the returned token pair.
    async fn token_request(&self, path: &str, field: &str, value: &str) -> AppResult<String> {
        let payload = self.post_token_endpoint(path, field, value).await?;
        let data = envelope_data(&payload)?;
        let pair = token_pair_from_data(&data)?;
        self.store
            .save_tokens(
                pair.access_token.clone(),
                pair.refresh_token,
                pair.access_expires_at,
                pair.refresh_expires_at,
            )
            .await?;
        Ok(pair.access_token)
    }

    /// Exchange a candidate API key for its token pair, persisting
    /// nothing. Unlike the lazy path (where any failure degrades to
    /// ServiceUnavailable), an error envelope here means CJ examined
    /// the key and refused it, so it maps to Validation — the admin
    /// typed a bad key, which is a different problem from CJ being
    /// down.
    async fn exchange_api_key(&self, api_key: &str) -> AppResult<CjTokenPair> {
        let payload = self
            .post_token_endpoint("/authentication/getAccessToken", "apiKey", api_key)
            .await?;
        let data = envelope_data(&payload).map_err(|err| match err {
            AppError::ServiceUnavailable(_) | AppError::NotFound(_) => AppError::Validation(
                "CJ rejected this API key — check the key and try again".into(),
            ),
            other => other,
        })?;
        token_pair_from_data(&data)
    }

    /// POST /authentication/logout with the access token in the
    /// CJ-Access-Token header, throttled like every other CJ call.
    async fn logout(&self, access_token: &str) -> AppResult<()> {
        self.throttle().await;
        let response = self
            .http
            .post(format!("{CJ_API_BASE}/authentication/logout"))
            .header("CJ-Access-Token", access_token)
            .json(&serde_json::json!({}))
            .send()
            .await
            .map_err(|e| {
                tracing::warn!("CJ logout request failed: {e}");
                AppError::ServiceUnavailable("CJ Dropshipping request failed".into())
            })?;
        if response.status().is_success() {
            Ok(())
        } else {
            tracing::warn!("CJ logout returned status {}", response.status());
            Err(AppError::ServiceUnavailable(
                "CJ Dropshipping request failed".into(),
            ))
        }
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

    /// One authenticated request of any method, returning the RAW
    /// envelope payload; on 401 the token is re-exchanged once.
    /// Used by the Batch B order calls, which unwrap the envelope
    /// with `envelope_data_verbose` / `envelope_ok_verbose` so CJ's
    /// own failure message (e.g. insufficient balance) reaches the
    /// admin instead of a generic failure. Every call carries the
    /// store's own `Referer` — CJ rejects order creation from CJ or
    /// partner referers (error 1603005).
    async fn authed_request(
        &self,
        method: reqwest::Method,
        path: &str,
        query: &[(&str, String)],
        body: Option<&Value>,
    ) -> AppResult<Value> {
        for attempt in 0..2 {
            let token = self.access_token(attempt > 0).await?;
            self.throttle().await;
            let mut request = self
                .http
                .request(method.clone(), format!("{CJ_API_BASE}{path}"))
                .header("CJ-Access-Token", &token)
                .header("Referer", STORE_REFERER)
                .query(query);
            if let Some(body) = body {
                request = request.json(body);
            }
            let response = request.send().await.map_err(|e| {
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
            return Ok(payload);
        }
        Err(AppError::ServiceUnavailable(
            "CJ Dropshipping request failed".into(),
        ))
    }

    /// Authenticated POST whose `data` the caller needs.
    async fn post_order_data(
        &self,
        path: &str,
        body: &Value,
        context: &str,
    ) -> AppResult<Value> {
        let payload = self
            .authed_request(reqwest::Method::POST, path, &[], Some(body))
            .await?;
        envelope_data_verbose(&payload, context)
    }

    /// Authenticated GET whose `data` the caller needs.
    async fn get_order_data(
        &self,
        path: &str,
        query: &[(&str, String)],
        context: &str,
    ) -> AppResult<Value> {
        let payload = self
            .authed_request(reqwest::Method::GET, path, query, None)
            .await?;
        envelope_data_verbose(&payload, context)
    }
}

/// Pull the token pair out of a token endpoint's `data` object.
fn token_pair_from_data(data: &Value) -> AppResult<CjTokenPair> {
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
    let access_expires_at = parse_cj_datetime(data.get("accessTokenExpiryDate"))
        .unwrap_or_else(|| {
            // CJ documents 180-day tokens; cache conservatively
            // for 24h when no expiry is reported, then refresh.
            BsonDateTime::from_millis(
                BsonDateTime::now().timestamp_millis() + 24 * 60 * 60 * 1000,
            )
        });
    let refresh_expires_at = parse_cj_datetime(data.get("refreshTokenExpiryDate"));
    Ok(CjTokenPair {
        access_token,
        refresh_token,
        access_expires_at,
        refresh_expires_at,
    })
}

/// Whether a CJ envelope reports success: an explicit `success`
/// flag wins, otherwise the numeric code decides (200 on API 2.0,
/// 0 on the legacy endpoints).
fn envelope_success(payload: &Value) -> bool {
    let code = payload.get("code").and_then(Value::as_i64);
    payload
        .get("success")
        .and_then(Value::as_bool)
        .unwrap_or(code.map(|c| c == 200 || c == 0).unwrap_or(true))
}

/// Build the admin-facing error for a failed Batch B envelope: CJ's
/// own message, capped, prefixed with what was being attempted.
/// Order operations are admin-only, and CJ's message is usually the
/// actionable part ("insufficient balance", "order cannot be
/// cancelled") — surfacing it beats a generic failure.
fn cj_envelope_error(payload: &Value, context: &str) -> AppError {
    let code = payload.get("code").and_then(Value::as_i64);
    let message = payload
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("unknown error");
    let message: String = message.chars().take(200).collect();
    tracing::warn!("CJ API error during {context} (code {code:?}): {message}");
    AppError::BadGateway(format!("CJ {context} failed: {message}"))
}

/// Unwrap an envelope for a Batch B call that needs `data`. Unlike
/// `envelope_data`, failures keep CJ's message (see
/// `cj_envelope_error`), and a successful-but-empty `data` is an
/// error rather than a NotFound — for order calls it means CJ
/// answered nonsense, not that an entity is missing.
fn envelope_data_verbose(payload: &Value, context: &str) -> AppResult<Value> {
    if !envelope_success(payload) {
        return Err(cj_envelope_error(payload, context));
    }
    match payload.get("data") {
        Some(Value::Null) | None => Err(AppError::BadGateway(format!(
            "CJ {context} failed: CJ returned an empty response"
        ))),
        Some(data) => Ok(data.clone()),
    }
}

/// Unwrap an envelope for a Batch B action call (confirm, pay,
/// cancel): success is all that matters — CJ answers these with
/// `data: null` or `data: true`, both fine.
fn envelope_ok_verbose(payload: &Value, context: &str) -> AppResult<()> {
    if envelope_success(payload) {
        Ok(())
    } else {
        Err(cj_envelope_error(payload, context))
    }
}

/// Unwrap CJ's `{code, result, message, data}` envelope.
///
/// Failure is checked FIRST: CJ error envelopes carry `data: null`,
/// so testing data before success (the old order) disguised every
/// CJ error — bad token, missing API permission, bad parameters —
/// as a misleading "CJ product not found" (the live search bug:
/// keyword search showed that error for every query). Failures now
/// surface CJ's own code and message; this integration is
/// admin-only, and CJ's message is the actionable diagnosis.
///
/// A successful envelope with `data: null` unwraps to `Value::Null`
/// and each caller decides what empty means: search maps it to an
/// empty list, product detail maps it to NotFound.
fn envelope_data(payload: &Value) -> AppResult<Value> {
    if !envelope_success(payload) {
        let code = payload.get("code").and_then(Value::as_i64);
        let message = payload
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("unknown error");
        let message: String = message.chars().take(200).collect();
        tracing::warn!("CJ API error (code {code:?}): {message}");
        return Err(AppError::ServiceUnavailable(format!(
            "CJ Dropshipping request failed (code {}): {message}",
            code.map(|c| c.to_string()).unwrap_or_else(|| "?".into())
        )));
    }
    match payload.get("data") {
        Some(Value::Null) | None => Ok(Value::Null),
        Some(data) => Ok(data.clone()),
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

    async fn exchange_api_key(&self, api_key: &str) -> AppResult<CjTokenPair> {
        // inherent method of the same name does the work
        CjHttpClient::exchange_api_key(self, api_key).await
    }

    async fn logout(&self, access_token: &str) -> AppResult<()> {
        CjHttpClient::logout(self, access_token).await
    }

    async fn search(
        &self,
        query: &str,
        page: u32,
        size: u32,
        category_id: Option<&str>,
    ) -> AppResult<Vec<CjSearchItem>> {
        let mut params = vec![
            ("keyWord", query.to_string()),
            ("page", page.to_string()),
            ("size", size.to_string()),
        ];
        if let Some(category_id) = category_id.filter(|c| !c.trim().is_empty()) {
            params.push(("categoryId", category_id.trim().to_string()));
        }
        let data = self.get_data("/product/listV2", &params).await?;
        let items = mapping::search_items(&data);
        if items.is_empty() {
            // CJ answered but nothing mapped — almost always a payload
            // shape change. Keep a truncated raw sample in the server
            // log so the drift is diagnosable instead of a silent
            // "no products found" in the admin.
            let raw = data.to_string();
            tracing::warn!(
                sample = %raw.chars().take(500).collect::<String>(),
                "CJ listV2 returned data that mapped to zero search items"
            );
        }
        Ok(items)
    }

    async fn product_detail(&self, cj_product_id: &str) -> AppResult<CjProductDetail> {
        let detail = self
            .get_data("/product/query", &[("pid", cj_product_id.to_string())])
            .await?;
        // Variants and stock are best-effort enrichments: a product
        // without variants (or a stock endpoint hiccup) must not fail
        // the whole preview/import. Stock comes from the dedicated
        // inventory endpoint — ONE getInventoryByPid call per product
        // gives exact per-variant totals summed across warehouses.
        let variants = self
            .get_data(
                "/product/variant/query",
                &[("pid", cj_product_id.to_string())],
            )
            .await
            .ok();
        let stock = self
            .get_data(
                "/product/stock/getInventoryByPid",
                &[("pid", cj_product_id.to_string())],
            )
            .await
            .ok();
        mapping::product_detail(&detail, variants.as_ref(), stock.as_ref())
    }

    async fn categories(&self) -> AppResult<Vec<CjCategoryNode>> {
        if let Some(cached) = self.categories_cache.lock().await.clone() {
            return Ok(cached);
        }
        let data = self.get_data("/product/getCategory", &[]).await?;
        let tree = mapping::category_tree(&data);
        *self.categories_cache.lock().await = Some(tree.clone());
        Ok(tree)
    }

    async fn warehouses(&self) -> AppResult<Vec<CjWarehouse>> {
        if let Some(cached) = self.warehouses_cache.lock().await.clone() {
            return Ok(cached);
        }
        let data = self.get_data("/product/globalWarehouseList", &[]).await?;
        let list = mapping::warehouses(&data);
        *self.warehouses_cache.lock().await = Some(list.clone());
        Ok(list)
    }

    async fn inventory_by_pid(&self, cj_product_id: &str) -> AppResult<CjProductStock> {
        let data = self
            .get_data(
                "/product/stock/getInventoryByPid",
                &[("pid", cj_product_id.to_string())],
            )
            .await?;
        Ok(mapping::inventory_by_pid(&data, cj_product_id))
    }

    async fn stock_by_vid(&self, cj_variant_id: &str) -> AppResult<CjVariantStock> {
        let data = self
            .get_data(
                "/product/stock/queryByVid",
                &[("vid", cj_variant_id.to_string())],
            )
            .await?;
        Ok(mapping::variant_stock(&data, cj_variant_id))
    }

    async fn stock_by_sku(&self, sku: &str) -> AppResult<CjVariantStock> {
        let data = self
            .get_data(
                "/product/stock/queryBySku",
                &[("sku", sku.to_string())],
            )
            .await?;
        Ok(mapping::variant_stock(&data, ""))
    }

    async fn freight_calculate(
        &self,
        start_country_code: &str,
        end_country_code: &str,
        items: &[CjFreightItem],
        zip: Option<&str>,
    ) -> AppResult<Vec<CjFreightQuote>> {
        let mut body = serde_json::json!({
            "startCountryCode": start_country_code,
            "endCountryCode": end_country_code,
            "products": items
                .iter()
                .map(|item| serde_json::json!({
                    "vid": item.cj_variant_id,
                    "quantity": item.quantity,
                }))
                .collect::<Vec<_>>(),
        });
        if let Some(zip) = zip.filter(|z| !z.trim().is_empty()) {
            body["zip"] = Value::String(zip.trim().to_string());
        }
        let data = self
            .post_order_data("/logistic/freightCalculate", &body, "freight quote")
            .await?;
        Ok(mapping::freight_quotes(&data))
    }

    async fn create_order(&self, payload: &Value) -> AppResult<CjCreatedOrder> {
        let data = self
            .post_order_data("/shopping/order/createOrderV3", payload, "order creation")
            .await?;
        Ok(mapping::created_order(&data))
    }

    async fn confirm_order(&self, cj_order_id: &str) -> AppResult<()> {
        let payload = self
            .authed_request(
                reqwest::Method::PATCH,
                "/shopping/confirmOrder",
                &[("orderId", cj_order_id.to_string())],
                None,
            )
            .await?;
        envelope_ok_verbose(&payload, "order confirmation")
    }

    async fn get_balance(&self) -> AppResult<CjBalance> {
        let data = self
            .get_order_data("/shopping/pay/getBalance", &[], "balance lookup")
            .await?;
        Ok(mapping::balance(&data))
    }

    async fn pay_balance(&self, cj_order_id: &str) -> AppResult<()> {
        let payload = self
            .authed_request(
                reqwest::Method::POST,
                "/shopping/pay/payBalance",
                &[],
                Some(&serde_json::json!({ "orderId": cj_order_id })),
            )
            .await?;
        envelope_ok_verbose(&payload, "balance payment")
    }

    async fn order_detail(&self, cj_order_id: &str) -> AppResult<CjOrderDetailInfo> {
        let data = self
            .get_order_data(
                "/shopping/getOrderDetail",
                &[("orderId", cj_order_id.to_string())],
                "order detail lookup",
            )
            .await?;
        Ok(mapping::order_detail_info(&data))
    }

    async fn cancel_order(&self, cj_order_id: &str) -> AppResult<()> {
        let payload = self
            .authed_request(
                reqwest::Method::POST,
                "/shopping/order/cancel",
                &[],
                Some(&serde_json::json!({ "orderId": cj_order_id })),
            )
            .await?;
        envelope_ok_verbose(&payload, "order cancellation")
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
    fn envelope_success_null_data_unwraps_to_null() {
        // Successful-but-empty: callers decide what empty means
        // (search → empty list, detail → NotFound downstream).
        let payload = serde_json::json!({"code": 200, "result": true, "data": null});
        assert_eq!(envelope_data(&payload).unwrap(), Value::Null);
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
    fn envelope_error_with_null_data_surfaces_cjs_message() {
        // Regression: CJ error envelopes carry data:null — checking
        // data before success turned every CJ failure into a fake
        // "CJ product not found", hiding the real cause (this is
        // what broke keyword search live).
        let payload = serde_json::json!({
            "code": 1602002, "result": false,
            "message": "No permission to call this interface", "data": null
        });
        let err = envelope_data(&payload).unwrap_err();
        assert!(matches!(err, AppError::ServiceUnavailable(_)));
        assert!(err.to_string().contains("1602002"));
        assert!(err.to_string().contains("No permission"));
    }

    #[test]
    fn verbose_envelope_surfaces_cjs_message_for_order_calls() {
        let payload = serde_json::json!({
            "code": 1605000,
            "result": false,
            "message": "Insufficient balance",
            "data": null
        });
        let err = envelope_data_verbose(&payload, "balance payment").unwrap_err();
        match err {
            AppError::BadGateway(message) => {
                assert!(message.contains("balance payment"), "{message}");
                assert!(message.contains("Insufficient balance"), "{message}");
            }
            other => panic!("expected BadGateway, got {other:?}"),
        }
        assert!(envelope_ok_verbose(&payload, "balance payment").is_err());
    }

    #[test]
    fn verbose_envelope_accepts_null_data_for_actions_only() {
        // Pay/confirm/cancel answer data: null on success.
        let payload = serde_json::json!({"code": 200, "result": true, "data": null});
        assert!(envelope_ok_verbose(&payload, "balance payment").is_ok());
        // …but a data call treats the same payload as a broken answer.
        assert!(matches!(
            envelope_data_verbose(&payload, "balance lookup"),
            Err(AppError::BadGateway(_))
        ));
        let with_data = serde_json::json!({"code": 200, "result": true, "data": {"amount": "1.00"}});
        assert_eq!(
            envelope_data_verbose(&with_data, "balance lookup").unwrap()["amount"],
            "1.00"
        );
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
