use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::model::{Inventory, Product, ProductImage, ProductVariant, Rating, Seo};

fn rfc3339(dt: mongodb::bson::DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

#[derive(Debug, Clone, Serialize)]
pub struct ProductImageResponse {
    pub url: String,
    pub alt: String,
    pub is_primary: bool,
    pub sort_order: i32,
}

impl From<&ProductImage> for ProductImageResponse {
    fn from(i: &ProductImage) -> Self {
        Self {
            url: i.url.clone(),
            alt: i.alt.clone(),
            is_primary: i.is_primary,
            sort_order: i.sort_order,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct VariantResponse {
    pub id: String,
    pub sku: String,
    pub name: String,
    pub attributes: BTreeMap<String, String>,
    pub price: i64,
    pub compare_at_price: Option<i64>,
    pub inventory: Inventory,
    pub is_active: bool,
}

impl From<&ProductVariant> for VariantResponse {
    fn from(v: &ProductVariant) -> Self {
        Self {
            id: v.id.to_hex(),
            sku: v.sku.clone(),
            name: v.name.clone(),
            attributes: v.attributes.clone(),
            price: v.price,
            compare_at_price: v.compare_at_price,
            inventory: v.inventory.clone(),
            is_active: v.is_active,
        }
    }
}

/// Product shape returned by the API. Prices are integer USD cents.
#[derive(Debug, Clone, Serialize)]
pub struct ProductResponse {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: String,
    pub short_description: String,
    pub category_id: String,
    pub sku: String,
    pub images: Vec<ProductImageResponse>,
    pub price: i64,
    pub compare_at_price: Option<i64>,
    pub currency: String,
    pub has_variants: bool,
    pub variants: Vec<VariantResponse>,
    pub inventory: Inventory,
    pub attributes: BTreeMap<String, String>,
    pub tags: Vec<String>,
    pub status: String,
    pub is_featured: bool,
    pub seo: Seo,
    pub rating: Rating,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Product> for ProductResponse {
    fn from(p: &Product) -> Self {
        Self {
            id: p.id.map(|id| id.to_hex()).unwrap_or_default(),
            name: p.name.clone(),
            slug: p.slug.clone(),
            description: p.description.clone(),
            short_description: p.short_description.clone(),
            category_id: p.category_id.to_hex(),
            sku: p.sku.clone(),
            images: p.images.iter().map(ProductImageResponse::from).collect(),
            price: p.price,
            compare_at_price: p.compare_at_price,
            currency: p.currency.clone(),
            has_variants: p.has_variants,
            variants: p.variants.iter().map(VariantResponse::from).collect(),
            inventory: p.inventory.clone(),
            attributes: p.attributes.clone(),
            tags: p.tags.clone(),
            status: p.status.clone(),
            is_featured: p.is_featured,
            seo: p.seo.clone(),
            rating: p.rating.clone(),
            created_at: rfc3339(p.created_at),
            updated_at: rfc3339(p.updated_at),
        }
    }
}

impl From<Product> for ProductResponse {
    fn from(p: Product) -> Self {
        Self::from(&p)
    }
}

// ---------------------------------------------------------------------------
// Requests
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize)]
pub struct ProductImageInput {
    pub url: String,
    #[serde(default)]
    pub alt: String,
    #[serde(default)]
    pub is_primary: bool,
    #[serde(default)]
    pub sort_order: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VariantInput {
    /// Existing variant id (hex) when updating; omit to create a new one.
    #[serde(default)]
    pub id: Option<String>,
    pub sku: String,
    pub name: String,
    #[serde(default)]
    pub attributes: BTreeMap<String, String>,
    pub price: i64,
    #[serde(default)]
    pub compare_at_price: Option<i64>,
    #[serde(default)]
    pub inventory: Inventory,
    #[serde(default = "default_true")]
    pub is_active: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub short_description: String,
    pub category_id: String,
    pub sku: String,
    #[serde(default)]
    pub images: Vec<ProductImageInput>,
    pub price: i64,
    #[serde(default)]
    pub compare_at_price: Option<i64>,
    #[serde(default)]
    pub variants: Vec<VariantInput>,
    #[serde(default)]
    pub inventory: Inventory,
    #[serde(default)]
    pub attributes: BTreeMap<String, String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub is_featured: bool,
    #[serde(default)]
    pub seo: Seo,
}

/// PATCH semantics: every field is optional; provided fields replace the
/// stored values (`variants`, when present, replaces the whole list —
/// keep the `id` of variants that should survive).
#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub short_description: Option<String>,
    #[serde(default)]
    pub category_id: Option<String>,
    #[serde(default)]
    pub sku: Option<String>,
    #[serde(default)]
    pub images: Option<Vec<ProductImageInput>>,
    #[serde(default)]
    pub price: Option<i64>,
    /// Note: because this is `Option`, sending `null` is indistinguishable
    /// from omitting the field; use `clear_compare_at_price` to remove it.
    #[serde(default)]
    pub compare_at_price: Option<i64>,
    #[serde(default)]
    pub clear_compare_at_price: bool,
    #[serde(default)]
    pub variants: Option<Vec<VariantInput>>,
    #[serde(default)]
    pub inventory: Option<Inventory>,
    #[serde(default)]
    pub attributes: Option<BTreeMap<String, String>>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub is_featured: Option<bool>,
    #[serde(default)]
    pub seo: Option<Seo>,
}

#[derive(Debug, Deserialize)]
pub struct SetStatusRequest {
    pub status: String,
}

/// Admin image upload (ImgBB): the file arrives as base64 JSON
/// through the BFF rather than as multipart, so it rides the same
/// server-side client as every other admin call and the ImgBB API
/// key never reaches the browser.
#[derive(Debug, Deserialize)]
pub struct UploadImageRequest {
    pub filename: String,
    pub data_base64: String,
}
