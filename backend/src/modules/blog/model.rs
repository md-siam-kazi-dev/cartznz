use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

pub const STATUS_DRAFT: &str = "draft";
pub const STATUS_PUBLISHED: &str = "published";
pub const STATUS_SCHEDULED: &str = "scheduled";

/// SEO fields carried on every post (admin-editable; the frontend
/// falls back to title/excerpt when a field is empty).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogSeo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub meta_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focus_keyword: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canonical_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub og_image: Option<String>,
    #[serde(default)]
    pub no_index: bool,
}

/// A blog article. Content is stored as TipTap-produced HTML plus
/// a derived plain-text rendering used for search and reading-time
/// computation. Visibility rule for the public site: a post is
/// public when it is `published`, or `scheduled` whose time has
/// come (see `is_public`); `published_at` is the display date.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogPost {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub title: String,
    pub slug: String,
    #[serde(default)]
    pub excerpt: String,
    #[serde(default)]
    pub content_html: String,
    /// Plain-text rendering of `content_html` (tags stripped,
    /// entities decoded) — kept in sync by the service on every
    /// write; used for search matching and word counts.
    #[serde(default)]
    pub content_text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub featured_image: Option<String>,
    pub author_id: ObjectId,
    /// Snapshot of the author's display name at write time, so the
    /// public site never needs a users lookup to render a byline.
    #[serde(default)]
    pub author_name: String,
    #[serde(default)]
    pub category_ids: Vec<ObjectId>,
    #[serde(default)]
    pub tag_ids: Vec<ObjectId>,
    #[serde(default)]
    pub related_product_ids: Vec<ObjectId>,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published_at: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scheduled_at: Option<DateTime>,
    #[serde(default)]
    pub reading_time_minutes: i32,
    #[serde(default)]
    pub view_count: i64,
    #[serde(default)]
    pub featured: bool,
    #[serde(default)]
    pub seo: BlogSeo,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

impl BlogPost {
    /// The public-visibility rule, shared by the query filter and
    /// unit tests: published posts are public; scheduled posts
    /// become public automatically once their time arrives.
    pub fn is_public(&self, now: DateTime) -> bool {
        match self.status.as_str() {
            STATUS_PUBLISHED => true,
            STATUS_SCHEDULED => self
                .scheduled_at
                .map(|at| at.timestamp_millis() <= now.timestamp_millis())
                .unwrap_or(false),
            _ => false,
        }
    }

    /// The date shown on the article: the publish date, or the
    /// scheduled date for a scheduled post gone live.
    pub fn display_date(&self) -> Option<DateTime> {
        self.published_at.or(self.scheduled_at)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogCategory {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub description: String,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BlogTag {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    pub slug: String,
    pub created_at: DateTime,
}
