use axum::Router;

use crate::state::AppState;

/// Audit logs are write-only from the application's perspective in
/// Phase 5 (entries are recorded by admin services); no read API yet.
pub fn router() -> Router<AppState> {
    Router::new()
}
