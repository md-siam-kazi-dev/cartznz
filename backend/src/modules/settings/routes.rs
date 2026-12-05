use axum::{extract::State, routing::get, Json, Router};

use crate::{
    common::{
        errors::AppResult,
        responses::{self, ApiResponse},
    },
    modules::auth::extractor::AdminUser,
    state::AppState,
};

use super::{dto::UpdateSettingsRequest, model::StoreSettings, service::SettingsService};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

/// Store settings (DATABASE.md section 18). Both endpoints are
/// admin-only via the AdminUser extractor.
async fn get_settings(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<StoreSettings> {
    let service = SettingsService::new(&state.db);
    Ok(responses::ok(
        "settings retrieved",
        service.get_settings().await?,
    ))
}

async fn update_settings(
    admin: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<UpdateSettingsRequest>,
) -> OkJson<StoreSettings> {
    let service = SettingsService::new(&state.db);
    Ok(responses::ok(
        "settings updated",
        service.update_settings(admin.0.user_id, input).await?,
    ))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/admin/settings", get(get_settings).put(update_settings))
}
