use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};

use crate::{
    common::{
        errors::AppResult,
        responses::{self, ApiResponse},
    },
    modules::auth::extractor::AdminUser,
    state::AppState,
};

use super::{
    dto::{AdjustInventoryRequest, AdjustInventoryResponse, LowStockEntry},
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

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/admin/products/:id/inventory/adjust", post(adjust))
        .route("/admin/inventory/low-stock", get(low_stock))
}
