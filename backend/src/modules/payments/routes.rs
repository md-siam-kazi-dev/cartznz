use axum::{
    body::Bytes,
    extract::State,
    http::HeaderMap,
    routing::post,
    Json, Router,
};

use crate::{
    common::{
        errors::{AppError, AppResult},
        responses::{self, ApiResponse},
    },
    state::AppState,
};

use super::service::{PaymentService, WebhookOutcome};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

/// Stripe webhook receiver. NO auth extractor: the Stripe-Signature
/// header is the authentication, verified against the RAW request
/// body — the body must not be parsed or re-serialized before this
/// handler runs.
async fn stripe_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> OkJson<WebhookOutcome> {
    let signature = headers
        .get("stripe-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or(AppError::Unauthorized)?;
    let service = PaymentService::new(&state.db, state.config.clone());
    let outcome = service.handle_webhook(&body, signature).await?;
    Ok(responses::ok("webhook processed", outcome))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/payments/webhook/stripe", post(stripe_webhook))
}
