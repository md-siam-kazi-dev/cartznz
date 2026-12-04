use axum::Router;

use crate::state::AppState;

/// Revenue, sales and reporting aggregations (backend-computed).
/// Phase 1 provides the module skeleton only; endpoints are added in
/// their scheduled phase.
pub fn router() -> Router<AppState> {
    Router::new()
}
