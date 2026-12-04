use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

use crate::{modules, state::AppState};

/// Liveness: the process is up. Does not touch dependencies.
pub async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "cartznz-api" }))
}

/// Readiness: the process is up and MongoDB answers a ping.
pub async fn ready(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<Value>, crate::common::errors::AppError> {
    crate::database::ping(&state.db)
        .await
        .map_err(|e| crate::common::errors::AppError::ServiceUnavailable(e.to_string()))?;
    Ok(Json(json!({ "status": "ready", "database": "ok" })))
}

pub fn api_router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .merge(modules::router())
}
