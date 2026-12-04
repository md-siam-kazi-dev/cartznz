use axum::{
    extract::{Path, Query, State},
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
    dto::{
        AdminReviewQuery, CreateReviewRequest, PublicReviewList, ReviewEligibility,
        ReviewReplyRequest, ReviewResponse, SetReviewStatusRequest, UpdateReviewRequest,
    },
    service::ReviewService,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

// ---------------------------------------------------------------------------
// Customer side
// ---------------------------------------------------------------------------

async fn create(
    user: AuthUser,
    State(state): State<AppState>,
    Path(product_id): Path<String>,
    Json(input): Json<CreateReviewRequest>,
) -> OkJson<ReviewResponse> {
    let service = ReviewService::new(&state.db);
    let review = service.create(user.user_id, &product_id, input).await?;
    Ok(responses::created("review submitted for moderation", review))
}

async fn list_public(
    State(state): State<AppState>,
    Path(product_id): Path<String>,
    Query(pagination): Query<PaginationParams>,
) -> OkJson<PublicReviewList> {
    let service = ReviewService::new(&state.db);
    Ok(responses::ok(
        "reviews retrieved",
        service.list_public(&product_id, &pagination).await?,
    ))
}

async fn eligibility(
    user: AuthUser,
    State(state): State<AppState>,
    Path(product_id): Path<String>,
) -> OkJson<ReviewEligibility> {
    let service = ReviewService::new(&state.db);
    Ok(responses::ok(
        "review eligibility retrieved",
        service.eligibility(user.user_id, &product_id).await?,
    ))
}

async fn update(
    user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpdateReviewRequest>,
) -> OkJson<ReviewResponse> {
    let service = ReviewService::new(&state.db);
    Ok(responses::ok(
        "review updated and resubmitted for moderation",
        service.update(user.user_id, &id, input).await?,
    ))
}

async fn delete_own(
    user: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<serde_json::Value> {
    let service = ReviewService::new(&state.db);
    service.delete(user.user_id, &id).await?;
    Ok(responses::ok(
        "review deleted",
        serde_json::json!({ "deleted": true }),
    ))
}

// ---------------------------------------------------------------------------
// Admin side (Phase 5)
// ---------------------------------------------------------------------------

async fn admin_list(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<AdminReviewQuery>,
) -> OkJson<PaginatedData<ReviewResponse>> {
    let service = ReviewService::new(&state.db);
    Ok(responses::ok(
        "reviews retrieved",
        service.admin_list(&query).await?,
    ))
}

async fn admin_status(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<SetReviewStatusRequest>,
) -> OkJson<ReviewResponse> {
    let service = ReviewService::new(&state.db);
    Ok(responses::ok(
        "review status updated",
        service
            .admin_set_status(admin.0.user_id, &id, &input.status)
            .await?,
    ))
}

async fn admin_reply(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<ReviewReplyRequest>,
) -> OkJson<ReviewResponse> {
    let service = ReviewService::new(&state.db);
    Ok(responses::ok(
        "store reply saved",
        service
            .admin_set_reply(admin.0.user_id, &id, &input.message)
            .await?,
    ))
}

async fn admin_delete_reply(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<ReviewResponse> {
    let service = ReviewService::new(&state.db);
    Ok(responses::ok(
        "store reply removed",
        service.admin_delete_reply(admin.0.user_id, &id).await?,
    ))
}

pub fn router() -> Router<AppState> {
    // NOTE: the path parameter is named `:slug` to match the products
    // module's wildcard at the same position (matchit rejects
    // conflicting wildcard names); the value is the product ID.
    Router::new()
        .route("/products/{slug}/reviews", post(create).get(list_public))
        .route("/products/{slug}/reviews/eligibility", get(eligibility))
        .route("/reviews/{id}", patch(update).delete(delete_own))
        .route("/admin/reviews", get(admin_list))
        .route("/admin/reviews/{id}/status", patch(admin_status))
        .route(
            "/admin/reviews/{id}/reply",
            post(admin_reply).patch(admin_reply).delete(admin_delete_reply),
        )
}
