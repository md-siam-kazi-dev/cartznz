//! Stripe payments (ARCHITECTURE.md section 9).
//!
//! Stripe is the only payment provider for Cartznz (global store, USD
//! only). This module mirrors the image-storage pattern: a real Stripe
//! implementation when `STRIPE_SECRET_KEY` is configured, and a
//! not-configured implementation that reports `PAYMENT_NOT_CONFIGURED`
//! (HTTP 501) — a payment is never fabricated.
//!
//! Stripe is called over plain HTTPS form-encoded requests; card data
//! never touches this server (the browser uses Stripe.js / the Payment
//! Element with the publishable key).

use hmac::{Hmac, Mac};
use serde::Deserialize;
use sha2::Sha256;

use crate::{
    common::errors::{AppError, AppResult},
    config::AppConfig,
};

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone)]
pub struct PaymentIntent {
    pub id: String,
    pub client_secret: Option<String>,
    pub status: String,
    pub amount: i64,
    pub currency: String,
}

#[derive(Debug, Clone)]
pub struct Refund {
    pub id: String,
    pub status: String,
    pub amount: i64,
}

/// Payment provider dispatch: Stripe when configured, otherwise every
/// operation fails with `PAYMENT_NOT_CONFIGURED` before any money moves.
pub enum PaymentGateway {
    Stripe(StripeGateway),
    NotConfigured,
}

impl PaymentGateway {
    pub fn from_config(config: &AppConfig) -> Self {
        match &config.stripe_secret_key {
            Some(secret) if !secret.is_empty() => Self::Stripe(StripeGateway {
                secret_key: secret.clone(),
                http: reqwest::Client::new(),
            }),
            _ => Self::NotConfigured,
        }
    }

    pub fn is_configured(&self) -> bool {
        matches!(self, Self::Stripe(_))
    }

    fn stripe(&self) -> AppResult<&StripeGateway> {
        match self {
            Self::Stripe(gateway) => Ok(gateway),
            Self::NotConfigured => Err(AppError::PaymentNotConfigured(
                "set STRIPE_SECRET_KEY to enable checkout".into(),
            )),
        }
    }

    pub async fn create_payment_intent(
        &self,
        amount_cents: i64,
        currency: &str,
        order_id: &str,
        order_number: &str,
    ) -> AppResult<PaymentIntent> {
        self.stripe()?
            .create_payment_intent(amount_cents, currency, order_id, order_number)
            .await
    }

    pub async fn retrieve_payment_intent(&self, intent_id: &str) -> AppResult<PaymentIntent> {
        self.stripe()?.retrieve_payment_intent(intent_id).await
    }

    pub async fn create_refund(
        &self,
        payment_intent_id: &str,
        amount_cents: Option<i64>,
    ) -> AppResult<Refund> {
        self.stripe()?
            .create_refund(payment_intent_id, amount_cents)
            .await
    }
}

pub struct StripeGateway {
    secret_key: String,
    http: reqwest::Client,
}

#[derive(Debug, Deserialize)]
struct StripeIntentResponse {
    id: String,
    client_secret: Option<String>,
    status: String,
    amount: i64,
    currency: String,
}

#[derive(Debug, Deserialize)]
struct StripeRefundResponse {
    id: String,
    status: String,
    amount: i64,
}

#[derive(Debug, Deserialize)]
struct StripeErrorResponse {
    error: Option<StripeErrorBody>,
}

#[derive(Debug, Deserialize)]
struct StripeErrorBody {
    message: Option<String>,
}

impl StripeGateway {
    const API_BASE: &'static str = "https://api.stripe.com/v1";

    async fn post_form<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        params: Vec<(&str, String)>,
    ) -> AppResult<T> {
        let response = self
            .http
            .post(format!("{}{path}", Self::API_BASE))
            .bearer_auth(&self.secret_key)
            .form(&params)
            .send()
            .await
            .map_err(|e| AppError::ServiceUnavailable(format!("stripe request failed: {e}")))?;
        Self::parse(response).await
    }

    async fn get<T: serde::de::DeserializeOwned>(&self, path: &str) -> AppResult<T> {
        let response = self
            .http
            .get(format!("{}{path}", Self::API_BASE))
            .bearer_auth(&self.secret_key)
            .send()
            .await
            .map_err(|e| AppError::ServiceUnavailable(format!("stripe request failed: {e}")))?;
        Self::parse(response).await
    }

    async fn parse<T: serde::de::DeserializeOwned>(response: reqwest::Response) -> AppResult<T> {
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|e| AppError::Internal(format!("stripe response read failed: {e}")))?;
        if !status.is_success() {
            let message = serde_json::from_str::<StripeErrorResponse>(&text)
                .ok()
                .and_then(|body| body.error)
                .and_then(|error| error.message)
                .unwrap_or_else(|| format!("stripe returned HTTP {status}"));
            tracing::error!("stripe API error ({status}): {message}");
            return Err(AppError::Internal(format!("stripe error: {message}")));
        }
        serde_json::from_str::<T>(&text)
            .map_err(|e| AppError::Internal(format!("stripe response parse failed: {e}")))
    }

    pub async fn create_payment_intent(
        &self,
        amount_cents: i64,
        currency: &str,
        order_id: &str,
        order_number: &str,
    ) -> AppResult<PaymentIntent> {
        let params = vec![
            ("amount", amount_cents.to_string()),
            ("currency", currency.to_lowercase()),
            ("automatic_payment_methods[enabled]", "true".to_string()),
            ("metadata[orderId]", order_id.to_string()),
            ("metadata[orderNumber]", order_number.to_string()),
        ];
        let intent: StripeIntentResponse = self.post_form("/payment_intents", params).await?;
        Ok(PaymentIntent {
            id: intent.id,
            client_secret: intent.client_secret,
            status: intent.status,
            amount: intent.amount,
            currency: intent.currency,
        })
    }

    pub async fn retrieve_payment_intent(&self, intent_id: &str) -> AppResult<PaymentIntent> {
        let intent: StripeIntentResponse =
            self.get(&format!("/payment_intents/{intent_id}")).await?;
        Ok(PaymentIntent {
            id: intent.id,
            client_secret: intent.client_secret,
            status: intent.status,
            amount: intent.amount,
            currency: intent.currency,
        })
    }

    /// Create a refund for a PaymentIntent. The function is exposed for
    /// the Phase 5 admin refund flow; nothing calls it in Phase 4.
    pub async fn create_refund(
        &self,
        payment_intent_id: &str,
        amount_cents: Option<i64>,
    ) -> AppResult<Refund> {
        let mut params = vec![("payment_intent", payment_intent_id.to_string())];
        if let Some(amount) = amount_cents {
            params.push(("amount", amount.to_string()));
        }
        let refund: StripeRefundResponse = self.post_form("/refunds", params).await?;
        Ok(Refund {
            id: refund.id,
            status: refund.status,
            amount: refund.amount,
        })
    }
}

// ---------------------------------------------------------------------------
// Webhook signature verification (Stripe's documented scheme)
// ---------------------------------------------------------------------------

/// Tolerance for the webhook timestamp, in seconds (Stripe recommends 5
/// minutes to bound replay attacks).
pub const WEBHOOK_TOLERANCE_SECONDS: i64 = 300;

/// Compute the expected `v1` signature for a webhook payload:
/// hex(HMAC-SHA256(secret, "{timestamp}.{payload}")).
pub fn expected_signature(secret: &str, timestamp: i64, payload: &[u8]) -> String {
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any length");
    mac.update(format!("{timestamp}.").as_bytes());
    mac.update(payload);
    hex::encode(mac.finalize().into_bytes())
}

/// Constant-time comparison of two hex strings (lengths leak, contents
/// do not).
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Verify a `Stripe-Signature` header against the raw request body.
/// Header format: `t=<unix ts>,v1=<hex>[,v1=<hex>...]` (several v1
/// values can appear during secret rotation; any match passes).
pub fn verify_signature(
    payload: &[u8],
    signature_header: &str,
    secret: &str,
    now_unix: i64,
) -> Result<(), String> {
    let mut timestamp: Option<i64> = None;
    let mut signatures: Vec<String> = Vec::new();
    for part in signature_header.split(',') {
        let part = part.trim();
        if let Some(value) = part.strip_prefix("t=") {
            timestamp = value.parse::<i64>().ok();
        } else if let Some(value) = part.strip_prefix("v1=") {
            signatures.push(value.to_string());
        }
    }
    let timestamp = timestamp.ok_or_else(|| "missing timestamp in signature header".to_string())?;
    if signatures.is_empty() {
        return Err("missing v1 signature in signature header".to_string());
    }
    if (now_unix - timestamp).abs() > WEBHOOK_TOLERANCE_SECONDS {
        return Err("webhook timestamp outside tolerance".to_string());
    }
    let expected = expected_signature(secret, timestamp, payload);
    if signatures
        .iter()
        .any(|sig| constant_time_eq(sig.as_bytes(), expected.as_bytes()))
    {
        Ok(())
    } else {
        Err("signature mismatch".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "whsec_test_secret";
    const NOW: i64 = 1_767_000_000;

    fn sign(payload: &[u8], timestamp: i64) -> String {
        format!(
            "t={timestamp},v1={}",
            expected_signature(SECRET, timestamp, payload)
        )
    }

    #[test]
    fn valid_signature_verifies() {
        let payload = br#"{"id":"evt_1","type":"payment_intent.succeeded"}"#;
        let header = sign(payload, NOW);
        assert!(verify_signature(payload, &header, SECRET, NOW).is_ok());
    }

    #[test]
    fn tampered_payload_fails() {
        let payload = br#"{"id":"evt_1","type":"payment_intent.succeeded"}"#;
        let header = sign(payload, NOW);
        let tampered = br#"{"id":"evt_1","type":"payment_intent.succeeded","amount":1}"#;
        assert!(verify_signature(tampered, &header, SECRET, NOW).is_err());
    }

    #[test]
    fn wrong_secret_fails() {
        let payload = b"{}";
        let header = sign(payload, NOW);
        assert!(verify_signature(payload, &header, "whsec_other", NOW).is_err());
    }

    #[test]
    fn expired_timestamp_fails() {
        let payload = b"{}";
        let header = sign(payload, NOW - WEBHOOK_TOLERANCE_SECONDS - 1);
        assert!(verify_signature(payload, &header, SECRET, NOW).is_err());
    }

    #[test]
    fn timestamp_at_tolerance_edge_passes() {
        let payload = b"{}";
        let header = sign(payload, NOW - WEBHOOK_TOLERANCE_SECONDS);
        assert!(verify_signature(payload, &header, SECRET, NOW).is_ok());
    }

    #[test]
    fn malformed_headers_fail() {
        assert!(verify_signature(b"{}", "", SECRET, NOW).is_err());
        assert!(verify_signature(b"{}", "v1=abc", SECRET, NOW).is_err());
        assert!(verify_signature(b"{}", "t=notanumber,v1=abc", SECRET, NOW).is_err());
    }

    #[test]
    fn not_configured_gateway_reports_501() {
        let gateway = PaymentGateway::NotConfigured;
        assert!(!gateway.is_configured());
        let err = match gateway.stripe() {
            Ok(_) => panic!("expected the not-configured error"),
            Err(err) => err,
        };
        assert!(matches!(err, AppError::PaymentNotConfigured(_)));
        assert_eq!(err.code(), "PAYMENT_NOT_CONFIGURED");
        assert_eq!(err.status(), axum::http::StatusCode::NOT_IMPLEMENTED);
    }
}
