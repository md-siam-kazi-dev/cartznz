use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};

use crate::{
    common::{
        errors::AppResult,
        responses::{self, ApiResponse, PaginatedData},
    },
    modules::auth::extractor::AdminUser,
    state::AppState,
};

use super::{
    dto::{
        AdjustInventoryRequest, AdjustInventoryResponse, InventoryListQuery,
        InventoryMovementResponse, LowStockEntry, MovementsQuery,
    },
    service::InventoryService,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

async fn adjust(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<AdjustInventoryRequest>,
) -> OkJson<AdjustInventoryResponse> {
    let service = InventoryService::new(&state.db);
    Ok(responses::ok(
        "inventory adjusted",
        service.adjust(&id, admin.0.user_id, input).await?,
    ))
}

async fn low_stock(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<Vec<LowStockEntry>> {
    let service = InventoryService::new(&state.db);
    Ok(responses::ok(
        "low stock products retrieved",
        service.low_stock().await?,
    ))
}

async fn list_stock(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<InventoryListQuery>,
) -> OkJson<Vec<LowStockEntry>> {
    let service = InventoryService::new(&state.db);
    Ok(responses::ok(
        "inventory retrieved",
        service.list_stock(&query).await?,
    ))
}

async fn movements(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<MovementsQuery>,
) -> OkJson<PaginatedData<InventoryMovementResponse>> {
    let service = InventoryService::new(&state.db);
    Ok(responses::ok(
        "inventory movements retrieved",
        service.movements(&query).await?,
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/admin/products/{id}/inventory/adjust", post(adjust))
        .route("/admin/inventory", get(list_stock))
        .route("/admin/inventory/low-stock", get(low_stock))
        .route("/admin/inventory/movements", get(movements))
}
