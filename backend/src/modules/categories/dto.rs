use serde::{Deserialize, Serialize};
use validator::Validate;

use super::model::Category;

fn rfc3339(dt: mongodb::bson::DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

/// Public/admin category shape returned by the API.
#[derive(Debug, Clone, Serialize)]
pub struct CategoryResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub image: Option<String>,
    pub parent_id: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Category> for CategoryResponse {
    fn from(c: &Category) -> Self {
        Self {
            id: c.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: c.name.clone(),
            slug: c.slug.clone(),
            description: c.description.clone(),
            image: c.image.clone(),
            parent_id: c.parent_id.map(|id| id.to_hex()),
            is_active: c.is_active,
            sort_order: c.sort_order,
            created_at: rfc3339(c.created_at),
            updated_at: rfc3339(c.updated_at),
        }
    }
}

impl From<Category> for CategoryResponse {
    fn from(c: Category) -> Self {
        Self::from(&c)
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateCategoryRequest {
    #[validate(length(min = 1, max = 120, message = "name is required (max 120 characters)"))]
    pub name: String,
    /// Optional: slugified and made unique when omitted.
    #[serde(default)]
    #[validate(length(max = 140))]
    pub slug: Option<String>,
    #[serde(default)]
    #[validate(length(max = 1000))]
    pub description: Option<String>,
    #[serde(default)]
    #[validate(length(max = 1000))]
    pub image: Option<String>,
    /// Parent category id (hex ObjectId), for subcategories.
    #[serde(default)]
    pub parent_id: Option<String>,
    #[serde(default)]
    pub is_active: Option<bool>,
    #[serde(default)]
    pub sort_order: Option<i32>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateCategoryRequest {
    #[serde(default)]
    #[validate(length(min = 1, max = 120, message = "name must be 1-120 characters"))]
    pub name: Option<String>,
    #[serde(default)]
    #[validate(length(max = 140))]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub parent_id: Option<String>,
    /// Set together with (or instead of) `parent_id` to detach a
    /// subcategory from its parent.
    #[serde(default)]
    pub clear_parent: bool,
    #[serde(default)]
    pub is_active: Option<bool>,
    #[serde(default)]
    pub sort_order: Option<i32>,
}
