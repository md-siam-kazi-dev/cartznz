use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::{get, patch, post},
    Json, Router,
};

use crate::{
    common::{
        errors::AppResult,
        pagination::PaginationParams,
        responses::{self, ApiResponse, PaginatedData},
    },
    modules::auth::extractor::{AdminUser, AuthUser},
    state::AppState,
};

use super::{
    admin::AdminOrderService,
    dto::{
        AdminOrderDetailResponse, AdminOrderListItem, AdminOrderQuery, CreateOrderRequest,
        CreateOrderResponse, OrderResponse, PreviewOrderRequest, PreviewOrderResponse,
        RefundOrderRequest, RefundOrderResponse, TrackingResponse, UpdateOrderNotesRequest,
        UpdateOrderStatusRequest,
    },
    service::{require_idempotency_key, OrderService},
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

async fn preview(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<PreviewOrderRequest>,
) -> OkJson<PreviewOrderResponse> {
    let service = OrderService::new(&state.db, state.config.clone());
    Ok(responses::ok(
        "order preview calculated",
        service
            .preview(user.user_id, &input.address, input.coupon_code.as_deref())
            .await?,
    ))
}

async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    headers: HeaderMap,
    Json(input): Json<CreateOrderRequest>,
) -> OkJson<CreateOrderResponse> {
    let idempotency_key = require_idempotency_key(
        headers.get("idempotency-key").and_then(|v| v.to_str().ok()),
    )?;
    let service = OrderService::new(&state.db, state.config.clone());
    let (created, was_created) = service
        .create_order(
            user.user_id,
            &input.address,
            input.customer_note,
            &idempotency_key,
        )
        .await?;
    if was_created {
        Ok(responses::created("order created", created))
    } else {
        Ok(responses::ok(
            "order already created for this idempotency key",
            created,
        ))
    }
}

async fn list_mine(
    State(state): State<AppState>,
    user: AuthUser,
    Query(pagination): Query<PaginationParams>,
) -> OkJson<PaginatedData<OrderResponse>> {
    let service = OrderService::new(&state.db, state.config.clone());
    Ok(responses::ok(
        "orders retrieved",
        service.list_mine(user.user_id, &pagination).await?,
    ))
}

async fn get_mine(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> OkJson<OrderResponse> {
    let service = OrderService::new(&state.db, state.config.clone());
    let order = service.get_mine(user.user_id, &id).await?;
    Ok(responses::ok("order retrieved", OrderResponse::from(&order)))
}

async fn tracking(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> OkJson<TrackingResponse> {
    let service = OrderService::new(&state.db, state.config.clone());
    Ok(responses::ok(
        "order tracking retrieved",
        service.tracking(user.user_id, &id).await?,
    ))
}

async fn cancel(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> OkJson<OrderResponse> {
    let service = OrderService::new(&state.db, state.config.clone());
    Ok(responses::ok(
        "order cancelled",
        service.cancel(user.user_id, &id).await?,
    ))
}

// ---------------------------------------------------------------------------
// Admin (Phase 5)
// ---------------------------------------------------------------------------

async fn admin_list(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<AdminOrderQuery>,
) -> OkJson<PaginatedData<AdminOrderListItem>> {
    let service = AdminOrderService::new(&state.db, state.config.clone());
    Ok(responses::ok(
        "orders retrieved",
        service.list(&query).await?,
    ))
}

async fn admin_get(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<AdminOrderDetailResponse> {
    let service = AdminOrderService::new(&state.db, state.config.clone());
    Ok(responses::ok(
        "order retrieved",
        service.get_detail(&id).await?,
    ))
}

async fn admin_status(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpdateOrderStatusRequest>,
) -> OkJson<AdminOrderDetailResponse> {
    let service = AdminOrderService::new(&state.db, state.config.clone());
    Ok(responses::ok(
        "order status updated",
        service.update_status(admin.0.user_id, &id, input).await?,
    ))
}

async fn admin_notes(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpdateOrderNotesRequest>,
) -> OkJson<AdminOrderDetailResponse> {
    let service = AdminOrderService::new(&state.db, state.config.clone());
    Ok(responses::ok(
        "order notes updated",
        service.update_notes(admin.0.user_id, &id, input).await?,
    ))
}

async fn admin_refund(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<RefundOrderRequest>,
) -> OkJson<RefundOrderResponse> {
    let service = AdminOrderService::new(&state.db, state.config.clone());
    Ok(responses::ok(
        "refund issued",
        service.refund(admin.0.user_id, &id, input).await?,
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/orders/preview", post(preview))
        .route("/orders", post(create).get(list_mine))
        .route("/orders/{id}", get(get_mine))
        .route("/orders/{id}/tracking", get(tracking))
        .route("/orders/{id}/cancel", post(cancel))
        .route("/admin/orders", get(admin_list))
        .route("/admin/orders/{id}", get(admin_get))
        .route("/admin/orders/{id}/status", patch(admin_status))
        .route("/admin/orders/{id}/notes", patch(admin_notes))
        .route("/admin/orders/{id}/refund", post(admin_refund))
}
