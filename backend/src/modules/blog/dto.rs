use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

use super::model::{BlogCategory, BlogPost, BlogSeo, BlogTag};

/// Blog dates must serialize as RFC 3339 strings — the same helper the
/// products and orders DTOs use. A raw `bson::DateTime` serializes as
/// `{"$date": {"$numberLong": ...}}`, which the frontend receives as an
/// object: `new Date(object)` is Invalid Date, which broke the live
/// sitemap (HTTP 500 once the first post was published), put
/// "Invalid Date" in the RSS pubDate, and "[object Object]" in the
/// article's published/modified meta. The frontend types already
/// declare these fields as ISO strings.
pub(crate) fn rfc3339(dt: DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

pub(crate) fn rfc3339_opt(dt: Option<DateTime>) -> Option<String> {
    dt.map(rfc3339)
}

// ---------------------------------------------------------------------------
// Responses
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedRef {
    pub id: String,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RelatedProduct {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub price: i64,
    pub image: Option<String>,
}

/// Card/list view of a post: everything the blog homepage, search
/// results and related-articles rails need, without the body.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogPostSummary {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub featured_image: Option<String>,
    pub author_name: String,
    pub categories: Vec<NamedRef>,
    pub tags: Vec<NamedRef>,
    pub status: String,
    pub published_at: Option<String>,
    pub reading_time_minutes: i32,
    pub view_count: i64,
    pub featured: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// The full article view: summary fields plus the body, SEO,
/// resolved related products, related articles and prev/next.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogPostDetail {
    #[serde(flatten)]
    pub summary: BlogPostSummary,
    pub content_html: String,
    pub seo: BlogSeo,
    pub related_products: Vec<RelatedProduct>,
    pub related_posts: Vec<BlogPostSummary>,
    pub previous: Option<BlogPostSummary>,
    pub next: Option<BlogPostSummary>,
}

/// Admin view: the raw document fields the CMS form edits,
/// including the body and the unresolved id lists.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogPostAdmin {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub excerpt: String,
    pub content_html: String,
    pub featured_image: Option<String>,
    pub author_name: String,
    pub category_ids: Vec<String>,
    pub tag_ids: Vec<String>,
    pub related_product_ids: Vec<String>,
    pub status: String,
    pub published_at: Option<String>,
    pub scheduled_at: Option<String>,
    pub reading_time_minutes: i32,
    pub view_count: i64,
    pub featured: bool,
    pub seo: BlogSeo,
    pub created_at: String,
    pub updated_at: String,
}

impl BlogPostAdmin {
    pub fn from_post(post: &BlogPost) -> Self {
        let ids = |v: &[ObjectId]| v.iter().map(|i| i.to_hex()).collect();
        Self {
            id: post.id.map(|i| i.to_hex()).unwrap_or_default(),
            title: post.title.clone(),
            slug: post.slug.clone(),
            excerpt: post.excerpt.clone(),
            content_html: post.content_html.clone(),
            featured_image: post.featured_image.clone(),
            author_name: post.author_name.clone(),
            category_ids: ids(&post.category_ids),
            tag_ids: ids(&post.tag_ids),
            related_product_ids: ids(&post.related_product_ids),
            status: post.status.clone(),
            published_at: rfc3339_opt(post.published_at),
            scheduled_at: rfc3339_opt(post.scheduled_at),
            reading_time_minutes: post.reading_time_minutes,
            view_count: post.view_count,
            featured: post.featured,
            seo: post.seo.clone(),
            created_at: rfc3339(post.created_at),
            updated_at: rfc3339(post.updated_at),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogCategoryResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub post_count: i64,
}

impl BlogCategoryResponse {
    pub fn from_category(category: &BlogCategory, post_count: i64) -> Self {
        Self {
            id: category.id.map(|i| i.to_hex()).unwrap_or_default(),
            name: category.name.clone(),
            slug: category.slug.clone(),
            description: category.description.clone(),
            post_count,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogTagResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub post_count: i64,
}

impl BlogTagResponse {
    pub fn from_tag(tag: &BlogTag, post_count: i64) -> Self {
        Self {
            id: tag.id.map(|i| i.to_hex()).unwrap_or_default(),
            name: tag.name.clone(),
            slug: tag.slug.clone(),
            post_count,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogStats {
    pub total: i64,
    pub published: i64,
    pub drafts: i64,
    pub scheduled: i64,
    pub recently_updated: Vec<BlogPostSummary>,
    pub most_viewed: Vec<BlogPostSummary>,
}

// ---------------------------------------------------------------------------
// Requests
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertPostRequest {
    pub title: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub excerpt: Option<String>,
    #[serde(default)]
    pub content_html: String,
    #[serde(default)]
    pub featured_image: Option<String>,
    #[serde(default)]
    pub category_ids: Vec<String>,
    #[serde(default)]
    pub tag_ids: Vec<String>,
    #[serde(default)]
    pub related_product_ids: Vec<String>,
    #[serde(default)]
    pub featured: bool,
    /// draft | published | scheduled — transitions are validated
    /// by the service; scheduled requires `scheduled_at`.
    #[serde(default)]
    pub status: Option<String>,
    /// RFC 3339 timestamp, required when status is scheduled.
    #[serde(default)]
    pub scheduled_at: Option<String>,
    #[serde(default)]
    pub seo: BlogSeo,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScheduleRequest {
    /// RFC 3339 timestamp in the future.
    pub scheduled_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertCategoryRequest {
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertTagRequest {
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
}

// ---------------------------------------------------------------------------
// Queries (direct fields — no #[serde(flatten)], per the project's
// serde_urlencoded lesson)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub category: Option<String>,
    pub tag: Option<String>,
    pub q: Option<String>,
    /// latest (default) | popular | trending
    pub sort: Option<String>,
    pub featured: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub q: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_post() -> BlogPost {
        let at = DateTime::from_millis(1_796_754_718_320);
        BlogPost {
            id: None,
            title: "Test".to_string(),
            slug: "test".to_string(),
            excerpt: String::new(),
            content_html: String::new(),
            content_text: String::new(),
            featured_image: None,
            author_id: ObjectId::new(),
            author_name: "siam".to_string(),
            category_ids: vec![],
            tag_ids: vec![],
            related_product_ids: vec![],
            status: "published".to_string(),
            published_at: Some(at),
            scheduled_at: None,
            reading_time_minutes: 8,
            view_count: 0,
            featured: false,
            seo: BlogSeo::default(),
            created_at: at,
            updated_at: at,
        }
    }

    /// Regression test: blog dates must serialize as RFC 3339 strings,
    /// not BSON `{"$date": ...}` objects — the object form made the
    /// live sitemap return 500, RSS show "Invalid Date", and article
    /// meta show "[object Object]".
    #[test]
    fn blog_dates_serialize_as_rfc3339_strings() {
        let json = serde_json::to_value(BlogPostAdmin::from_post(&sample_post()))
            .expect("admin view serializes");
        assert!(!json.to_string().contains("$date"), "no $date objects: {json}");
        assert_eq!(json["publishedAt"], "2026-12-08T18:31:58.320+00:00");
        assert_eq!(json["createdAt"], "2026-12-08T18:31:58.320+00:00");
        assert_eq!(json["updatedAt"], "2026-12-08T18:31:58.320+00:00");
        assert!(json["scheduledAt"].is_null());
    }
}
