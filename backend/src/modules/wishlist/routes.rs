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
    modules::auth::extractor::AuthUser,
    state::AppState,
};

use super::{
    dto::{AddWishlistRequest, WishlistResponse},
    service::WishlistService,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

async fn get_wishlist(
    State(state): State<AppState>,
    user: AuthUser,
) -> OkJson<WishlistResponse> {
    let service = WishlistService::new(&state.db);
    Ok(responses::ok(
        "wishlist retrieved",
        service.get(user.user_id).await?,
    ))
}

async fn add(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<AddWishlistRequest>,
) -> OkJson<WishlistResponse> {
    let service = WishlistService::new(&state.db);
    Ok(responses::ok(
        "product added to wishlist",
        service.add(user.user_id, &input.product_id).await?,
    ))
}

async fn remove(
    State(state): State<AppState>,
    user: AuthUser,
    Path(product_id): Path<String>,
) -> OkJson<WishlistResponse> {
    let service = WishlistService::new(&state.db);
    Ok(responses::ok(
        "product removed from wishlist",
        service.remove(user.user_id, &product_id).await?,
    ))
}

async fn move_to_cart(
    State(state): State<AppState>,
    user: AuthUser,
    Path(product_id): Path<String>,
) -> OkJson<crate::modules::cart::dto::CartResponse> {
    let service = WishlistService::new(&state.db);
    Ok(responses::ok(
        "product moved to cart",
        service.move_to_cart(user.user_id, &product_id).await?,
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/wishlist", get(get_wishlist).post(add))
        .route("/wishlist/{productId}", axum::routing::delete(remove))
        .route("/wishlist/{productId}/move-to-cart", post(move_to_cart))
}
