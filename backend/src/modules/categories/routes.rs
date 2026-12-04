use axum::{
    extract::{Path, State},
    routing::{get, patch},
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
    dto::{CategoryResponse, CreateCategoryRequest, UpdateCategoryRequest},
    service::CategoryService,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

async fn list_public(State(state): State<AppState>) -> OkJson<Vec<CategoryResponse>> {
    let service = CategoryService::new(&state.db);
    Ok(responses::ok(
        "categories retrieved",
        service.list_public().await?,
    ))
}

async fn get_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> OkJson<CategoryResponse> {
    let service = CategoryService::new(&state.db);
    Ok(responses::ok(
        "category retrieved",
        service.get_public_by_slug(&slug).await?,
    ))
}

async fn list_admin(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<Vec<CategoryResponse>> {
    let service = CategoryService::new(&state.db);
    Ok(responses::ok("categories retrieved", service.list_all().await?))
}

async fn create(
    _admin: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<CreateCategoryRequest>,
) -> OkJson<CategoryResponse> {
    let service = CategoryService::new(&state.db);
    Ok(responses::created(
        "category created",
        service.create(input).await?,
    ))
}

async fn update(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpdateCategoryRequest>,
) -> OkJson<CategoryResponse> {
    let service = CategoryService::new(&state.db);
    Ok(responses::ok(
        "category updated",
        service.update(&id, input).await?,
    ))
}

async fn remove(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<serde_json::Value> {
    let service = CategoryService::new(&state.db);
    service.delete(&id).await?;
    Ok(responses::ok("category deleted", serde_json::json!(null)))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/categories", get(list_public))
        .route("/categories/{slug}", get(get_by_slug))
        .route("/admin/categories", get(list_admin).post(create))
        .route("/admin/categories/{id}", patch(update).delete(remove))
}
