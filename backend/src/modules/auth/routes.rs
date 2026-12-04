use axum::Router;

use crate::state::AppState;

/// Authentication: registration, login, JWT access/refresh tokens, Argon2id hashing. Implemented in Phase 2.
/// Phase 1 provides the module skeleton only; endpoints are added in
/// their scheduled phase.
pub fn router() -> Router<AppState> {
    Router::new()
}
