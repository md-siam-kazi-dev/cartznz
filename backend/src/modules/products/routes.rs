use axum::Router;

use crate::state::AppState;

/// Product CRUD, search and variants. Implemented in Phase 3.
/// Phase 1 provides the module skeleton only; endpoints are added in
/// their scheduled phase.
pub fn router() -> Router<AppState> {
    Router::new()
}
