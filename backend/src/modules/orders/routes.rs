use axum::{
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::{get, post},
    Json, Router,
};

use crate::{
    common::{
        errors::AppResult,
        pagination::PaginationParams,
        responses::{self, ApiResponse, PaginatedData},
    },
    modules::auth::extractor::AuthUser,
    state::AppState,
};

use super::{
    dto::{
        CreateOrderRequest, CreateOrderResponse, OrderResponse, PreviewOrderRequest,
        PreviewOrderResponse, TrackingResponse,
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

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/orders/preview", post(preview))
        .route("/orders", post(create).get(list_mine))
        .route("/orders/:id", get(get_mine))
        .route("/orders/:id/tracking", get(tracking))
        .route("/orders/:id/cancel", post(cancel))
}
