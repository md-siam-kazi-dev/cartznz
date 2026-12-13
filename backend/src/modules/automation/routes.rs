//! Automation API: lets the owner's scheduled agent publish blog
//! posts without a browser sign-in. Guarded by a shared secret in
//! the `x-automation-key` header, configured via AUTOMATION_API_KEY.
//! When the env var is unset every route reports not-configured, so
//! the surface is inert until the owner enables it.

use axum::{
    extract::{DefaultBodyLimit, Query, State},
    http::HeaderMap,
    routing::{get, post},
    Json, Router,
};
use mongodb::bson::doc;
use serde::Deserialize;

use crate::{
    common::{
        errors::{AppError, AppResult},
        responses::{self, ApiResponse, PaginatedData},
        slug::slugify,
    },
    infrastructure::storage::{ImgbbStorage, UploadedImage},
    modules::{
        blog::{
            dto::{
                AdminListQuery, BlogPostAdmin, BlogPostSummary, UpsertCategoryRequest,
                UpsertPostRequest, UpsertTagRequest,
            },
            model::BlogSeo,
            service::BlogService,
        },
        products::dto::UploadImageRequest,
        users::model::User,
    },
    state::AppState,
};

type OkJson<T> = AppResult<(axum::http::StatusCode, Json<ApiResponse<T>>)>;

const IMAGE_UPLOAD_BODY_LIMIT: usize = 16 * 1024 * 1024;

/// Constant-time-ish comparison so the key cannot be probed byte by
/// byte through response timing.
fn key_matches(expected: &str, provided: &str) -> bool {
    let (a, b) = (expected.as_bytes(), provided.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn require_key(state: &AppState, headers: &HeaderMap) -> AppResult<()> {
    let expected = state
        .config
        .automation_api_key
        .as_deref()
        .ok_or_else(|| {
            AppError::StorageNotConfigured(
                "AUTOMATION_NOT_CONFIGURED: set AUTOMATION_API_KEY to enable the automation API"
                    .into(),
            )
        })?;
    let provided = headers
        .get("x-automation-key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if key_matches(expected, provided) {
        Ok(())
    } else {
        Err(AppError::Unauthorized)
    }
}

async fn admin_author_id(state: &AppState) -> AppResult<mongodb::bson::oid::ObjectId> {
    let users = state.db.collection::<User>("users");
    let admin = users
        .find_one(doc! { "role": "admin" })
        .await?
        .ok_or_else(|| AppError::Internal("no admin user exists to author posts".into()))?;
    admin
        .id
        .ok_or_else(|| AppError::Internal("admin user has no id".into()))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AutomationSeo {
    #[serde(default)]
    meta_title: Option<String>,
    #[serde(default)]
    meta_description: Option<String>,
    #[serde(default)]
    focus_keyword: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AutomationPostRequest {
    title: String,
    #[serde(default)]
    slug: Option<String>,
    #[serde(default)]
    excerpt: Option<String>,
    content_html: String,
    #[serde(default)]
    featured_image: Option<String>,
    /// Category by display name; created when missing.
    #[serde(default)]
    category_name: Option<String>,
    /// Tags by display name; created when missing.
    #[serde(default)]
    tag_names: Vec<String>,
    /// draft | published | scheduled (scheduled needs scheduled_at).
    #[serde(default)]
    status: Option<String>,
    #[serde(default)]
    scheduled_at: Option<String>,
    #[serde(default)]
    seo: Option<AutomationSeo>,
}

async fn create_post(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<AutomationPostRequest>,
) -> OkJson<BlogPostAdmin> {
    require_key(&state, &headers)?;
    let author_id = admin_author_id(&state).await?;
    let service = BlogService::new(&state.db);

    let mut category_ids = Vec::new();
    if let Some(name) = input
        .category_name
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
    {
        let slug = slugify(name);
        let existing = service
            .list_categories(false)
            .await?
            .into_iter()
            .find(|c| c.slug == slug);
        let id = match existing {
            Some(c) => c.id,
            None => {
                service
                    .create_category(
                        author_id,
                        UpsertCategoryRequest {
                            name: name.to_string(),
                            slug: None,
                            description: None,
                        },
                    )
                    .await?
                    .id
            }
        };
        category_ids.push(id);
    }

    let mut tag_ids = Vec::new();
    let existing_tags = service.list_tags(false).await?;
    for name in input
        .tag_names
        .iter()
        .map(|n| n.trim())
        .filter(|n| !n.is_empty())
    {
        let slug = slugify(name);
        let id = match existing_tags.iter().find(|t| t.slug == slug) {
            Some(t) => t.id.clone(),
            None => {
                service
                    .create_tag(
                        author_id,
                        UpsertTagRequest {
                            name: name.to_string(),
                            slug: None,
                        },
                    )
                    .await?
                    .id
            }
        };
        if !tag_ids.contains(&id) {
            tag_ids.push(id);
        }
    }

    let seo = input.seo.map(|s| BlogSeo {
        meta_title: s.meta_title,
        meta_description: s.meta_description,
        focus_keyword: s.focus_keyword,
        canonical_url: None,
        og_image: None,
        no_index: false,
    });

    let post = service
        .create_post(
            author_id,
            UpsertPostRequest {
                title: input.title,
                slug: input.slug,
                excerpt: input.excerpt,
                content_html: input.content_html,
                featured_image: input.featured_image,
                category_ids,
                tag_ids,
                related_product_ids: Vec::new(),
                featured: false,
                status: input.status,
                scheduled_at: input.scheduled_at,
                seo: seo.unwrap_or_default(),
            },
        )
        .await?;
    Ok(responses::created("article created", post))
}

async fn list_posts(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<AdminListQuery>,
) -> OkJson<PaginatedData<BlogPostSummary>> {
    require_key(&state, &headers)?;
    let service = BlogService::new(&state.db);
    Ok(responses::ok(
        "articles retrieved",
        service.list_admin(query).await?,
    ))
}

async fn upload_image(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<UploadImageRequest>,
) -> OkJson<UploadedImage> {
    require_key(&state, &headers)?;
    let storage = ImgbbStorage::from_config(&state.config);
    let uploaded = storage.upload(&input.filename, &input.data_base64).await?;
    Ok(responses::ok("image uploaded", uploaded))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/automation/blog/posts",
            get(list_posts).post(create_post),
        )
        .route(
            "/automation/images/upload",
            post(upload_image).layer(DefaultBodyLimit::max(IMAGE_UPLOAD_BODY_LIMIT)),
        )
}

#[cfg(test)]
mod tests {
    use super::key_matches;

    #[test]
    fn key_comparison() {
        assert!(key_matches("secret-key", "secret-key"));
        assert!(!key_matches("secret-key", "secret-kez"));
        assert!(!key_matches("secret-key", "short"));
        assert!(!key_matches("secret-key", ""));
    }
}
