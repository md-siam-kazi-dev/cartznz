use axum::{
    extract::{Query, State},
    routing::get,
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
    dto::{DashboardOverview, OverviewQuery},
    service::AnalyticsService,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

/// Dashboard overview KPIs (Phase 5). Deep analytics reports arrive
/// in Phase 6.
async fn overview(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<OverviewQuery>,
) -> OkJson<DashboardOverview> {
    let service = AnalyticsService::new(&state.db);
    Ok(responses::ok(
        "dashboard overview retrieved",
        service.overview(query.days.unwrap_or(30)).await?,
    ))
}

pub fn router() -> Router<AppState> {
    Router::new().route("/admin/dashboard/overview", get(overview))
}
