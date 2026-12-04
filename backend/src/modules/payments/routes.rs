use axum::Router;

use crate::state::AppState;

/// Payments. Stripe is the sole payment provider for Cartznz (global store, USD only): Payment Intents, webhook confirmation and refunds live here.
/// Phase 1 provides the module skeleton only; endpoints are added in
/// their scheduled phase.
pub fn router() -> Router<AppState> {
    Router::new()
}
