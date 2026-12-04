use axum::{
    extract::{Path, State},
    routing::{get, patch, post},
    Json, Router,
};

use crate::{
    common::{
        errors::AppResult,
        responses::{self, ApiResponse},
    },
    modules::auth::extractor::AuthUser,
    state::AppState,
};

use super::{
    dto::{
        AddCartItemRequest, ApplyCouponRequest, CartResponse, MergeCartRequest,
        UpdateCartItemRequest,
    },
    service::CartService,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

async fn get_cart(State(state): State<AppState>, user: AuthUser) -> OkJson<CartResponse> {
    let service = CartService::new(&state.db);
    Ok(responses::ok(
        "cart retrieved",
        service.cart_response(user.user_id).await?,
    ))
}

async fn add_item(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<AddCartItemRequest>,
) -> OkJson<CartResponse> {
    let service = CartService::new(&state.db);
    Ok(responses::ok(
        "item added to cart",
        service
            .add_item(
                user.user_id,
                &input.product_id,
                input.variant_id.as_deref(),
                input.quantity,
            )
            .await?,
    ))
}

async fn update_item(
    State(state): State<AppState>,
    user: AuthUser,
    Path(item_id): Path<String>,
    Json(input): Json<UpdateCartItemRequest>,
) -> OkJson<CartResponse> {
    let service = CartService::new(&state.db);
    Ok(responses::ok(
        "cart item updated",
        service
            .update_item_quantity(user.user_id, &item_id, input.quantity)
            .await?,
    ))
}

async fn remove_item(
    State(state): State<AppState>,
    user: AuthUser,
    Path(item_id): Path<String>,
) -> OkJson<CartResponse> {
    let service = CartService::new(&state.db);
    Ok(responses::ok(
        "cart item removed",
        service.remove_item(user.user_id, &item_id).await?,
    ))
}

async fn clear_cart(State(state): State<AppState>, user: AuthUser) -> OkJson<CartResponse> {
    let service = CartService::new(&state.db);
    Ok(responses::ok(
        "cart cleared",
        service.clear(user.user_id).await?,
    ))
}

async fn merge_cart(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<MergeCartRequest>,
) -> OkJson<CartResponse> {
    let service = CartService::new(&state.db);
    let items = input
        .items
        .into_iter()
        .map(|i| (i.product_id, i.variant_id, i.quantity))
        .collect();
    Ok(responses::ok(
        "guest cart merged",
        service.merge_guest_items(user.user_id, items).await?,
    ))
}

async fn apply_coupon(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<ApplyCouponRequest>,
) -> OkJson<CartResponse> {
    let service = CartService::new(&state.db);
    Ok(responses::ok(
        "coupon applied",
        service.apply_coupon(user.user_id, &input.code).await?,
    ))
}

async fn remove_coupon(State(state): State<AppState>, user: AuthUser) -> OkJson<CartResponse> {
    let service = CartService::new(&state.db);
    Ok(responses::ok(
        "coupon removed",
        service.remove_coupon(user.user_id).await?,
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/cart", get(get_cart).delete(clear_cart))
        .route("/cart/items", post(add_item))
        .route("/cart/items/{itemId}", patch(update_item).delete(remove_item))
        .route("/cart/merge", post(merge_cart))
        .route("/cart/coupon", post(apply_coupon).delete(remove_coupon))
}
