use axum::{
    extract::{Path, Query, State},
    routing::{get, patch},
    Json, Router,
};
use serde_json::{json, Value};

use crate::{
    common::{
        errors::AppResult,
        pagination::PaginationParams,
        responses::{self, ApiResponse, PaginatedData},
    },
    modules::auth::extractor::AdminUser,
    state::AppState,
};

use super::{
    admin::{
        AdminCustomerDetail, AdminCustomerListItem, AdminCustomerQuery,
        AdminCustomerService, SetCustomerStatusRequest,
    },
    dto::UserResponse,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

/// Phase-2 placeholder for the admin area: proves the `require_admin`
/// guard end-to-end (customers get 403, unauthenticated callers 401).
async fn admin_ping(
    _admin: AdminUser,
) -> AppResult<(axum::http::StatusCode, Json<ApiResponse<Value>>)> {
    Ok(responses::ok(
        "admin access granted",
        json!({ "area": "admin", "status": "ok" }),
    ))
}

// ---------------------------------------------------------------------------
// Admin customers (Phase 5)
// ---------------------------------------------------------------------------

async fn list_customers(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<AdminCustomerQuery>,
) -> OkJson<PaginatedData<AdminCustomerListItem>> {
    let service = AdminCustomerService::new(&state.db);
    Ok(responses::ok(
        "customers retrieved",
        service.list(&query).await?,
    ))
}

async fn get_customer(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(pagination): Query<PaginationParams>,
) -> OkJson<AdminCustomerDetail> {
    let service = AdminCustomerService::new(&state.db);
    Ok(responses::ok(
        "customer retrieved",
        service.detail(&id, &pagination).await?,
    ))
}

async fn set_customer_status(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<SetCustomerStatusRequest>,
) -> OkJson<UserResponse> {
    let service = AdminCustomerService::new(&state.db);
    Ok(responses::ok(
        if input.is_active {
            "customer unblocked"
        } else {
            "customer blocked"
        },
        service
            .set_status(admin.0.user_id, &id, input.is_active)
            .await?,
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/admin/ping", get(admin_ping))
        .route("/admin/customers", get(list_customers))
        .route("/admin/customers/{id}", get(get_customer))
        .route("/admin/customers/{id}/status", patch(set_customer_status))
}
