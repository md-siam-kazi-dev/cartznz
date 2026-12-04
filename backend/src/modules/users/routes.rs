use axum::{routing::get, Router};
use serde_json::{json, Value};

use crate::{
    common::{errors::AppResult, responses},
    modules::auth::extractor::AdminUser,
    state::AppState,
};

/// Phase-2 placeholder for the admin area: proves the `require_admin`
/// guard end-to-end (customers get 403, unauthenticated callers 401).
/// Real admin resources arrive with their own phases.
async fn admin_ping(_admin: AdminUser) -> AppResult<(axum::http::StatusCode, axum::Json<crate::common::responses::ApiResponse<Value>>)> {
    Ok(responses::ok("admin access granted", json!({ "area": "admin", "status": "ok" })))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/admin/ping", get(admin_ping))
}
