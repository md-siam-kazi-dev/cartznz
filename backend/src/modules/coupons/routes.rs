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
    admin::AdminCouponService,
    dto::{AdminCouponQuery, CouponResponse, CreateCouponRequest, UpdateCouponRequest},
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

async fn create(
    admin: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<CreateCouponRequest>,
) -> OkJson<CouponResponse> {
    let service = AdminCouponService::new(&state.db);
    let coupon = service.create(admin.0.user_id, input).await?;
    Ok(responses::created("coupon created", coupon))
}

async fn list(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<AdminCouponQuery>,
) -> OkJson<PaginatedData<CouponResponse>> {
    let service = AdminCouponService::new(&state.db);
    Ok(responses::ok(
        "coupons retrieved",
        service.list(&query).await?,
    ))
}

async fn get_one(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<CouponResponse> {
    let service = AdminCouponService::new(&state.db);
    Ok(responses::ok(
        "coupon retrieved",
        service.get(&id).await?,
    ))
}

async fn update(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpdateCouponRequest>,
) -> OkJson<CouponResponse> {
    let service = AdminCouponService::new(&state.db);
    Ok(responses::ok(
        "coupon updated",
        service.update(admin.0.user_id, &id, input).await?,
    ))
}

async fn delete(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<serde_json::Value> {
    let service = AdminCouponService::new(&state.db);
    service.delete(admin.0.user_id, &id).await?;
    Ok(responses::ok(
        "coupon deleted",
        serde_json::json!({ "deleted": true }),
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/admin/coupons", post(create).get(list))
        .route(
            "/admin/coupons/{id}",
            get(get_one).patch(update).delete(delete),
        )
}
