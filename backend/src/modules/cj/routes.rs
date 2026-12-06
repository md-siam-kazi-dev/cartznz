//! CJ Dropshipping admin routes. Every handler takes the
//! `AdminUser` extractor first — anonymous callers get 401 and
//! non-admin customers 403 before any CJ or database work happens.
//! When no CJ API key is stored, the catalog endpoints answer
//! 501 CJ_NOT_CONFIGURED (the same pattern as Google sign-in).

use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};

use crate::{
    common::{
        errors::AppResult,
        responses::{self, ApiResponse},
    },
    modules::{auth::extractor::AdminUser, products::dto::ProductResponse},
    state::AppState,
};

use super::{
    dto::{
        CjCategoryNodeResponse, CjFreightQuoteResponse, CjFulfillmentResponse,
        CjFulfillmentViewResponse, CjProductPreview, CjProductStockResponse,
        CjSearchItemResponse, CjSearchQuery, CjSettingsResponse,
        CjWarehouseResponse, CreateCjOrderRequest, FreightQuoteRequest,
        ImportRequest, SyncAllResponse, UpdateCjSettingsRequest,
    },
    fulfillment::CjFulfillmentService,
    service::{CjService, CjSettingsService},
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

fn settings_service(
    state: &AppState,
) -> CjSettingsService<'_, super::client::CjHttpClient> {
    CjSettingsService::new(&state.db, state.cj_store.clone(), &state.cj_client)
}

fn catalog_service<'a>(state: &'a AppState) -> CjService<'a, super::client::CjHttpClient> {
    CjService::new(&state.db, &state.cj_client)
}

fn fulfillment_service<'a>(
    state: &'a AppState,
) -> CjFulfillmentService<'a, super::client::CjHttpClient> {
    CjFulfillmentService::new(&state.db, &state.cj_client)
}

// --- Connection settings ---------------------------------------------------

async fn get_settings(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<CjSettingsResponse> {
    Ok(responses::ok(
        "CJ connection status retrieved",
        settings_service(&state).status().await?,
    ))
}

async fn update_settings(
    admin: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<UpdateCjSettingsRequest>,
) -> OkJson<CjSettingsResponse> {
    Ok(responses::ok(
        "CJ API key saved",
        settings_service(&state)
            .update_key(admin.0.user_id, input)
            .await?,
    ))
}

async fn delete_settings(
    admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<CjSettingsResponse> {
    Ok(responses::ok(
        "CJ API key removed",
        settings_service(&state).remove_key(admin.0.user_id).await?,
    ))
}

// --- Catalog -----------------------------------------------------------------

async fn search(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<CjSearchQuery>,
) -> OkJson<Vec<CjSearchItemResponse>> {
    let items = catalog_service(&state)
        .search(
            &query.keyword(),
            query.page(),
            query.size(),
            query.category_id().as_deref(),
        )
        .await?;
    Ok(responses::ok("CJ products retrieved", items))
}

async fn categories(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<Vec<CjCategoryNodeResponse>> {
    let tree = catalog_service(&state).categories().await?;
    Ok(responses::ok("CJ categories retrieved", tree))
}

async fn warehouses(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<Vec<CjWarehouseResponse>> {
    let list = catalog_service(&state).warehouses().await?;
    Ok(responses::ok("CJ warehouses retrieved", list))
}

async fn product_stock(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<CjProductStockResponse> {
    let stock = catalog_service(&state).product_stock(&id).await?;
    Ok(responses::ok("CJ product stock retrieved", stock))
}

async fn preview(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(cj_pid): Path<String>,
) -> OkJson<CjProductPreview> {
    let preview = catalog_service(&state).preview(&cj_pid).await?;
    Ok(responses::ok("CJ product retrieved", preview))
}

async fn import(
    _admin: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<ImportRequest>,
) -> OkJson<ProductResponse> {
    let product = catalog_service(&state).import(input).await?;
    Ok(responses::created("CJ product imported as draft", product))
}

async fn sync_one(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<ProductResponse> {
    let product = catalog_service(&state).sync_one(&id).await?;
    Ok(responses::ok("product synced from CJ", product))
}

async fn sync_all(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<SyncAllResponse> {
    let summary = catalog_service(&state).sync_all().await?;
    Ok(responses::ok("CJ sync completed", summary))
}

// --- Order fulfillment (Batch B) ---------------------------------------------
// Every handler is an explicit admin action: freight quotes, order
// creation and payment happen ONLY here, never from checkout or a
// webhook.

async fn get_fulfillment(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> OkJson<CjFulfillmentViewResponse> {
    let view = fulfillment_service(&state).view(&order_id).await?;
    Ok(responses::ok("CJ fulfillment retrieved", view))
}

async fn freight(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(order_id): Path<String>,
    Json(input): Json<FreightQuoteRequest>,
) -> OkJson<Vec<CjFreightQuoteResponse>> {
    let quotes = fulfillment_service(&state).freight(&order_id, input).await?;
    Ok(responses::ok("CJ freight quotes retrieved", quotes))
}

async fn create_fulfillment(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(order_id): Path<String>,
    Json(input): Json<CreateCjOrderRequest>,
) -> OkJson<CjFulfillmentResponse> {
    let record = fulfillment_service(&state)
        .create(admin.0.user_id, &order_id, input)
        .await?;
    Ok(responses::created("CJ order created", record))
}

async fn confirm_pay_fulfillment(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> OkJson<CjFulfillmentResponse> {
    let record = fulfillment_service(&state)
        .confirm_pay(admin.0.user_id, &order_id)
        .await?;
    Ok(responses::ok("CJ order confirmed and paid", record))
}

async fn sync_fulfillment(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> OkJson<CjFulfillmentResponse> {
    let record = fulfillment_service(&state)
        .sync(admin.0.user_id, &order_id)
        .await?;
    Ok(responses::ok("CJ fulfillment synced", record))
}

async fn cancel_fulfillment(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(order_id): Path<String>,
) -> OkJson<CjFulfillmentResponse> {
    let record = fulfillment_service(&state)
        .cancel(admin.0.user_id, &order_id)
        .await?;
    Ok(responses::ok("CJ order cancelled", record))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/admin/cj/settings",
            get(get_settings).put(update_settings).delete(delete_settings),
        )
        .route("/admin/cj/search", get(search))
        .route("/admin/cj/categories", get(categories))
        .route("/admin/cj/warehouses", get(warehouses))
        .route("/admin/cj/products/{cj_pid}", get(preview))
        .route("/admin/cj/import", post(import))
        .route("/admin/cj/products/{id}/stock", get(product_stock))
        .route("/admin/cj/products/{id}/sync", post(sync_one))
        .route("/admin/cj/sync-all", post(sync_all))
        .route("/admin/cj/orders/{order_id}", get(get_fulfillment))
        .route("/admin/cj/orders/{order_id}/freight", post(freight))
        .route("/admin/cj/orders/{order_id}/create", post(create_fulfillment))
        .route(
            "/admin/cj/orders/{order_id}/confirm-pay",
            post(confirm_pay_fulfillment),
        )
        .route("/admin/cj/orders/{order_id}/sync", post(sync_fulfillment))
        .route(
            "/admin/cj/orders/{order_id}/cancel",
            post(cancel_fulfillment),
        )
}
