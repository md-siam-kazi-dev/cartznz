use std::collections::BTreeMap;

use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

pub const STATUS_DRAFT: &str = "draft";
pub const STATUS_ACTIVE: &str = "active";
pub const STATUS_ARCHIVED: &str = "archived";
pub const STATUSES: [&str; 3] = [STATUS_DRAFT, STATUS_ACTIVE, STATUS_ARCHIVED];

/// Product image metadata — DATABASE.md section 7.1. Binary data never
/// lives in MongoDB; images are hosted by the storage provider and only
/// their URLs are stored here.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductImage {
    pub url: String,
    #[serde(default)]
    pub alt: String,
    #[serde(default)]
    pub is_primary: bool,
    #[serde(default)]
    pub sort_order: i32,
}

/// Stock for a product or a single variant — DATABASE.md section 7.5.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Inventory {
    #[serde(default)]
    pub quantity: i64,
    #[serde(default)]
    pub reserved: i64,
    #[serde(default = "default_true")]
    pub track_inventory: bool,
    #[serde(default)]
    pub low_stock_threshold: i64,
}

impl Default for Inventory {
    fn default() -> Self {
        Self {
            quantity: 0,
            reserved: 0,
            track_inventory: true,
            low_stock_threshold: 0,
        }
    }
}

/// One purchasable variant (size, color, …) — DATABASE.md section 7.4.
/// Inventory is tracked at this level for variant products.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProductVariant {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub sku: String,
    pub name: String,
    #[serde(default)]
    pub attributes: BTreeMap<String, String>,
    pub price: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compare_at_price: Option<i64>,
    #[serde(default)]
    pub inventory: Inventory,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Seo {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub keywords: Vec<String>,
}

/// Rating summary, maintained by the reviews module (Phase 5+).
/// Read-only for the catalog: products are created with a zero rating.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Rating {
    #[serde(default)]
    pub average: f64,
    #[serde(default)]
    pub count: i64,
}

/// Product document — DATABASE.md section 7. MongoDB field names are
/// camelCase (DATABASE.md section 2); the API shape is `dto::ProductResponse`.
/// Prices are integer USD cents; `currency` is always "USD".
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub name: String,
    pub slug: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub short_description: String,
    pub category_id: ObjectId,
    pub sku: String,
    #[serde(default)]
    pub images: Vec<ProductImage>,
    pub price: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compare_at_price: Option<i64>,
    #[serde(default = "default_currency")]
    pub currency: String,
    #[serde(default)]
    pub has_variants: bool,
    #[serde(default)]
    pub variants: Vec<ProductVariant>,
    #[serde(default)]
    pub inventory: Inventory,
    #[serde(default)]
    pub attributes: BTreeMap<String, String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default)]
    pub seo: Seo,
    #[serde(default)]
    pub rating: Rating,
    /// Denormalized availability flag, recomputed on every write by
    /// `validate::compute_in_stock`, so the public listing can filter by
    /// availability with a plain indexed field.
    #[serde(default)]
    pub in_stock: bool,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

fn default_true() -> bool {
    true
}

fn default_currency() -> String {
    "USD".to_string()
}

fn default_status() -> String {
    STATUS_DRAFT.to_string()
}
