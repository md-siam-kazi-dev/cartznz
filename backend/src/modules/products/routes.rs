use axum::{
    extract::{DefaultBodyLimit, Path, Query, State},
    routing::{get, patch, post},
    Json, Router,
};

use crate::{
    common::{
        errors::AppResult,
        responses::{self, ApiResponse, PaginatedData},
    },
    infrastructure::storage::{CloudinaryStorage, ImageStorage, ImgbbStorage, UploadedImage},
    modules::auth::extractor::AdminUser,
    state::AppState,
};

use super::{
    dto::{
        CreateProductRequest, ProductResponse, SetStatusRequest, UpdateProductRequest,
        UploadImageRequest,
    },
    query::{ProductQuery, RawProductQuery},
    service::ProductService,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

// ---------------------------------------------------------------------------
// Public
// ---------------------------------------------------------------------------

async fn list_public(
    State(state): State<AppState>,
    Query(raw): Query<RawProductQuery>,
) -> OkJson<PaginatedData<ProductResponse>> {
    let query = ProductQuery::parse(raw)?;
    let service = ProductService::new(&state.db);
    let page = service.list_public(&query).await?;
    Ok(responses::ok("products retrieved", page))
}

async fn featured(State(state): State<AppState>) -> OkJson<Vec<ProductResponse>> {
    let service = ProductService::new(&state.db);
    Ok(responses::ok(
        "featured products retrieved",
        service.featured(12).await?,
    ))
}

async fn best_selling(State(state): State<AppState>) -> OkJson<Vec<ProductResponse>> {
    let service = ProductService::new(&state.db);
    Ok(responses::ok(
        "best-selling products retrieved",
        service.best_selling(12).await?,
    ))
}

async fn get_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> OkJson<ProductResponse> {
    let service = ProductService::new(&state.db);
    Ok(responses::ok(
        "product retrieved",
        service.get_public_by_slug(&slug).await?,
    ))
}

async fn related(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> OkJson<Vec<ProductResponse>> {
    let service = ProductService::new(&state.db);
    Ok(responses::ok(
        "related products retrieved",
        service.related(&slug, 8).await?,
    ))
}

// ---------------------------------------------------------------------------
// Admin
// ---------------------------------------------------------------------------

async fn list_admin(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(raw): Query<RawProductQuery>,
) -> OkJson<PaginatedData<ProductResponse>> {
    let query = ProductQuery::parse(raw)?;
    let service = ProductService::new(&state.db);
    let page = service.list_admin(&query).await?;
    Ok(responses::ok("products retrieved", page))
}

async fn create(
    _admin: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<CreateProductRequest>,
) -> OkJson<ProductResponse> {
    let service = ProductService::new(&state.db);
    Ok(responses::created(
        "product created",
        service.create(input).await?,
    ))
}

async fn get_admin(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<ProductResponse> {
    let service = ProductService::new(&state.db);
    Ok(responses::ok(
        "product retrieved",
        service.get_admin(&id).await?,
    ))
}

async fn update(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpdateProductRequest>,
) -> OkJson<ProductResponse> {
    let service = ProductService::new(&state.db);
    Ok(responses::ok(
        "product updated",
        service.update(&id, input).await?,
    ))
}

/// DELETE archives the product (status = archived); products are never
/// hard-deleted because historical orders reference them.
async fn archive(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<ProductResponse> {
    let service = ProductService::new(&state.db);
    Ok(responses::ok(
        "product archived",
        service.archive(&id).await?,
    ))
}

async fn set_status(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<SetStatusRequest>,
) -> OkJson<ProductResponse> {
    let service = ProductService::new(&state.db);
    Ok(responses::ok(
        "product status updated",
        service.set_status(&id, input).await?,
    ))
}

/// Ask the image-storage provider for the parameters a direct browser
/// upload needs. With no Cloudinary credentials configured this returns
/// 501 IMAGE_STORAGE_NOT_CONFIGURED — it never fabricates a signature.
async fn upload_signature(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<crate::infrastructure::storage::UploadSignature> {
    let storage = CloudinaryStorage::from_config(&state.config);
    let signature = storage.upload_signature()?;
    Ok(responses::ok("upload signature created", signature))
}

/// Body cap for the image-upload route only: a 10 MB image travels
/// as ~13.3 MB of base64 JSON, far above the global 2 MB API cap
/// (app.rs MAX_BODY_BYTES), so this route raises its own limit.
const IMAGE_UPLOAD_BODY_LIMIT: usize = 16 * 1024 * 1024;

/// Upload one product image to ImgBB through this backend (the API
/// key stays server-side) and return the hosted URLs to store on the
/// product. With no ImgBB key configured this returns 501
/// IMAGE_STORAGE_NOT_CONFIGURED.
async fn upload_image(
    _admin: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<UploadImageRequest>,
) -> OkJson<UploadedImage> {
    let storage = ImgbbStorage::from_config(&state.config);
    let uploaded = storage.upload(&input.filename, &input.data_base64).await?;
    Ok(responses::ok("image uploaded", uploaded))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/products", get(list_public))
        .route("/products/featured", get(featured))
        .route("/products/best-selling", get(best_selling))
        .route("/products/{slug}", get(get_by_slug))
        .route("/products/{slug}/related", get(related))
        .route("/admin/products", get(list_admin).post(create))
        .route(
            "/admin/products/images/upload-signature",
            post(upload_signature),
        )
        .route(
            "/admin/products/images/upload",
            post(upload_image).layer(DefaultBodyLimit::max(IMAGE_UPLOAD_BODY_LIMIT)),
        )
        .route(
            "/admin/products/{id}",
            get(get_admin).patch(update).delete(archive),
        )
        .route("/admin/products/{id}/status", patch(set_status))
}
