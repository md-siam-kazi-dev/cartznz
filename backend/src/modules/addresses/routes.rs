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
    modules::auth::extractor::AuthUser,
    state::AppState,
};

use super::{
    dto::{AddressInput, AddressResponse},
    service::AddressService,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

async fn list(State(state): State<AppState>, user: AuthUser) -> OkJson<Vec<AddressResponse>> {
    let service = AddressService::new(&state.db);
    Ok(responses::ok(
        "addresses retrieved",
        service.list(user.user_id).await?,
    ))
}

async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<AddressInput>,
) -> OkJson<AddressResponse> {
    let service = AddressService::new(&state.db);
    Ok(responses::created(
        "address created",
        service.create(user.user_id, input).await?,
    ))
}

async fn update(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(input): Json<AddressInput>,
) -> OkJson<AddressResponse> {
    let service = AddressService::new(&state.db);
    Ok(responses::ok(
        "address updated",
        service.update(user.user_id, &id, input).await?,
    ))
}

async fn remove(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> OkJson<serde_json::Value> {
    let service = AddressService::new(&state.db);
    service.delete(user.user_id, &id).await?;
    Ok(responses::ok(
        "address deleted",
        serde_json::json!({ "deleted": true }),
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/addresses", get(list).post(create))
        .route("/addresses/{id}", patch(update).delete(remove))
}
