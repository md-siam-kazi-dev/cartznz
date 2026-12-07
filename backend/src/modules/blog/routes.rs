use axum::{
    extract::{Path, Query, State},
    routing::{get, post},
    Json, Router,
};

use mongodb::bson::oid::ObjectId;

use crate::{
    common::{
        errors::{AppError, AppResult},
        responses::{self, ApiResponse, PaginatedData},
    },
    modules::auth::extractor::AdminUser,
    state::AppState,
};

use super::{
    dto::{
        AdminListQuery, BlogCategoryResponse, BlogPostAdmin, BlogPostDetail, BlogPostSummary,
        BlogStats, BlogTagResponse, PublicListQuery, ScheduleRequest, UpsertCategoryRequest,
        UpsertPostRequest, UpsertTagRequest,
    },
    service::BlogService,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

fn parse_id(raw: &str) -> AppResult<ObjectId> {
    ObjectId::parse_str(raw).map_err(|_| AppError::Validation(format!("invalid id: {raw}")))
}

// ---------------------------------------------------------------------------
// Public
// ---------------------------------------------------------------------------

async fn list_posts(
    State(state): State<AppState>,
    Query(query): Query<PublicListQuery>,
) -> OkJson<PaginatedData<BlogPostSummary>> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok("articles retrieved", service.list_public(query).await?))
}

async fn get_post(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> OkJson<BlogPostDetail> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "article retrieved",
        service.get_public_by_slug(&slug).await?,
    ))
}

async fn posts_for_product(
    State(state): State<AppState>,
    Path(product_id): Path<String>,
) -> OkJson<Vec<BlogPostSummary>> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "articles retrieved",
        service.list_for_product(&product_id).await?,
    ))
}

async fn list_categories_public(
    State(state): State<AppState>,
) -> OkJson<Vec<BlogCategoryResponse>> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "blog categories retrieved",
        service.list_categories(true).await?,
    ))
}

async fn list_tags_public(State(state): State<AppState>) -> OkJson<Vec<BlogTagResponse>> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "blog tags retrieved",
        service.list_tags(true).await?,
    ))
}

// ---------------------------------------------------------------------------
// Admin
// ---------------------------------------------------------------------------

async fn stats(_admin: AdminUser, State(state): State<AppState>) -> OkJson<BlogStats> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok("blog stats retrieved", service.stats().await?))
}

async fn list_posts_admin(
    _admin: AdminUser,
    State(state): State<AppState>,
    Query(query): Query<AdminListQuery>,
) -> OkJson<PaginatedData<BlogPostSummary>> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok("articles retrieved", service.list_admin(query).await?))
}

async fn get_post_admin(
    _admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<BlogPostAdmin> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "article retrieved",
        service.get_admin(parse_id(&id)?).await?,
    ))
}

async fn create_post(
    admin: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<UpsertPostRequest>,
) -> OkJson<BlogPostAdmin> {
    let service = BlogService::new(&state.db);
    Ok(responses::created(
        "article created",
        service.create_post(admin.0.user_id, input).await?,
    ))
}

async fn update_post(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpsertPostRequest>,
) -> OkJson<BlogPostAdmin> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "article updated",
        service.update_post(admin.0.user_id, parse_id(&id)?, input).await?,
    ))
}

async fn delete_post(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<()> {
    let service = BlogService::new(&state.db);
    service.delete_post(admin.0.user_id, parse_id(&id)?).await?;
    Ok(responses::ok("article deleted", ()))
}

async fn publish_post(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<BlogPostAdmin> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "article published",
        service.publish_post(admin.0.user_id, parse_id(&id)?).await?,
    ))
}

async fn schedule_post(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<ScheduleRequest>,
) -> OkJson<BlogPostAdmin> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "article scheduled",
        service
            .schedule_post(admin.0.user_id, parse_id(&id)?, input)
            .await?,
    ))
}

async fn unpublish_post(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<BlogPostAdmin> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "article unpublished",
        service.unpublish_post(admin.0.user_id, parse_id(&id)?).await?,
    ))
}

async fn list_categories_admin(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<Vec<BlogCategoryResponse>> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "blog categories retrieved",
        service.list_categories(false).await?,
    ))
}

async fn create_category(
    admin: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<UpsertCategoryRequest>,
) -> OkJson<BlogCategoryResponse> {
    let service = BlogService::new(&state.db);
    Ok(responses::created(
        "blog category created",
        service.create_category(admin.0.user_id, input).await?,
    ))
}

async fn update_category(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpsertCategoryRequest>,
) -> OkJson<BlogCategoryResponse> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "blog category updated",
        service
            .update_category(admin.0.user_id, parse_id(&id)?, input)
            .await?,
    ))
}

async fn delete_category(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<()> {
    let service = BlogService::new(&state.db);
    service.delete_category(admin.0.user_id, parse_id(&id)?).await?;
    Ok(responses::ok("blog category deleted", ()))
}

async fn list_tags_admin(
    _admin: AdminUser,
    State(state): State<AppState>,
) -> OkJson<Vec<BlogTagResponse>> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "blog tags retrieved",
        service.list_tags(false).await?,
    ))
}

async fn create_tag(
    admin: AdminUser,
    State(state): State<AppState>,
    Json(input): Json<UpsertTagRequest>,
) -> OkJson<BlogTagResponse> {
    let service = BlogService::new(&state.db);
    Ok(responses::created(
        "blog tag created",
        service.create_tag(admin.0.user_id, input).await?,
    ))
}

async fn update_tag(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(input): Json<UpsertTagRequest>,
) -> OkJson<BlogTagResponse> {
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "blog tag updated",
        service.update_tag(admin.0.user_id, parse_id(&id)?, input).await?,
    ))
}

async fn delete_tag(
    admin: AdminUser,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> OkJson<()> {
    let service = BlogService::new(&state.db);
    service.delete_tag(admin.0.user_id, parse_id(&id)?).await?;
    Ok(responses::ok("blog tag deleted", ()))
}

pub fn router() -> Router<AppState> {
    Router::new()
        // Public blog API.
        .route("/blog/posts", get(list_posts))
        .route("/blog/search", get(list_posts))
        .route("/blog/posts/by-product/{product_id}", get(posts_for_product))
        .route("/blog/posts/{slug}", get(get_post))
        .route("/blog/categories", get(list_categories_public))
        .route("/blog/tags", get(list_tags_public))
        // Admin CMS API.
        .route("/admin/blog/stats", get(stats))
        .route("/admin/blog/posts", get(list_posts_admin).post(create_post))
        .route(
            "/admin/blog/posts/{id}",
            get(get_post_admin).put(update_post).delete(delete_post),
        )
        .route("/admin/blog/posts/{id}/publish", post(publish_post))
        .route("/admin/blog/posts/{id}/schedule", post(schedule_post))
        .route("/admin/blog/posts/{id}/unpublish", post(unpublish_post))
        .route(
            "/admin/blog/categories",
            get(list_categories_admin).post(create_category),
        )
        .route(
            "/admin/blog/categories/{id}",
            axum::routing::put(update_category).delete(delete_category),
        )
        .route("/admin/blog/tags", get(list_tags_admin).post(create_tag))
        .route(
            "/admin/blog/tags/{id}",
            axum::routing::put(update_tag).delete(delete_tag),
        )
}
