use axum::{
    body::Body,
    extract::{Query, State},
    http::{header, StatusCode},
    response::Response,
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
    dto::{
        CartsReport, CouponsReport, CustomersReport, DashboardOverview, ExportQuery,
        InventoryQuery, InventoryReport, OverviewQuery, ProductsQuery, ProductsReport,
        RangeQuery, SalesQuery, SalesReport,
    },
    service::AnalyticsService,
};

type OkJson<T> = AppResult<(StatusCode, Json<ApiResponse<T>>)>;

/// Dashboard overview KPIs (Phase 5).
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

/// Phase 6 — sales time series (PRD section 6.9).
async fn sales(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<SalesQuery>,
) -> OkJson<SalesReport> {
    let service = AnalyticsService::new(&state.db);
    Ok(responses::ok(
        "sales analytics retrieved",
        service.sales(&query).await?,
    ))
}

/// Phase 6 — per-product performance.
async fn products(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<ProductsQuery>,
) -> OkJson<ProductsReport> {
    let service = AnalyticsService::new(&state.db);
    Ok(responses::ok(
        "product analytics retrieved",
        service.products_report(&query).await?,
    ))
}

/// Phase 6 — customer analytics.
async fn customers(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<RangeQuery>,
) -> OkJson<CustomersReport> {
    let service = AnalyticsService::new(&state.db);
    Ok(responses::ok(
        "customer analytics retrieved",
        service.customers_report(&query).await?,
    ))
}

/// Phase 6 — inventory health (current state; the only parameter is
/// the dead-stock window).
async fn inventory(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<InventoryQuery>,
) -> OkJson<InventoryReport> {
    let service = AnalyticsService::new(&state.db);
    Ok(responses::ok(
        "inventory analytics retrieved",
        service.inventory_report(&query).await?,
    ))
}

/// Phase 6 — coupon performance.
async fn coupons(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<RangeQuery>,
) -> OkJson<CouponsReport> {
    let service = AnalyticsService::new(&state.db);
    Ok(responses::ok(
        "coupon analytics retrieved",
        service.coupons_report(&query).await?,
    ))
}

/// Phase 6 — cart insights (active vs abandoned server carts).
async fn carts(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<CartsReport> {
    let service = AnalyticsService::new(&state.db);
    Ok(responses::ok(
        "cart analytics retrieved",
        service.carts_report().await?,
    ))
}

/// Phase 6 — CSV export. Streams the generated document as a file
/// download; the export itself is audit-logged in the service.
async fn export(
    admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<ExportQuery>,
) -> AppResult<Response> {
    let service = AnalyticsService::new(&state.db);
    let (filename, content) = service.export(admin.0.user_id, &query).await?;
    let stream = futures_util::stream::once(async move { Ok::<_, std::io::Error>(content) });
    let response = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/csv; charset=utf-8")
        .header(
            header::CONTENT_DISPOSITION,
            format!("attachment; filename=\"{filename}\""),
        )
        .body(Body::from_stream(stream))
        .map_err(|e| crate::common::errors::AppError::Internal(e.to_string()))?;
    Ok(response)
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/admin/dashboard/overview", get(overview))
        .route("/admin/analytics/sales", get(sales))
        .route("/admin/analytics/products", get(products))
        .route("/admin/analytics/customers", get(customers))
        .route("/admin/analytics/inventory", get(inventory))
        .route("/admin/analytics/coupons", get(coupons))
        .route("/admin/analytics/carts", get(carts))
        .route("/admin/analytics/export", get(export))
}
