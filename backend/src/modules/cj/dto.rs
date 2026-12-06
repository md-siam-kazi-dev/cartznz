//! API shapes for the CJ admin endpoints. These are the ONLY CJ
//! shapes the frontend ever sees: normalized, with CJ cost and the
//! computed selling price (cost + 50%) side by side. Raw CJ payloads
//! are never forwarded.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::mapping::{sell_price_cents, CjProductDetail, CjSearchItem};

#[derive(Debug, Deserialize)]
pub struct CjSearchQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub size: Option<u32>,
}

impl CjSearchQuery {
    pub fn page(&self) -> u32 {
        self.page.unwrap_or(1).max(1)
    }
    /// CJ's list endpoint accepts up to 100 per page; the admin UI
    /// works in smaller batches.
    pub fn size(&self) -> u32 {
        self.size.unwrap_or(20).clamp(1, 50)
    }
    pub fn keyword(&self) -> String {
        self.q.clone().unwrap_or_default().trim().to_string()
    }
}

#[derive(Debug, Serialize)]
pub struct CjSearchItemResponse {
    pub cj_product_id: String,
    pub name: String,
    pub sku: String,
    pub image: Option<String>,
    pub cost_cents: i64,
    /// Selling price if imported now: cost + 50%.
    pub sell_price_cents: i64,
    pub stock: i64,
    /// Set when this CJ product is already imported: the Cartznz
    /// product id (the draft the admin can jump to).
    pub imported_product_id: Option<String>,
}

impl CjSearchItemResponse {
    pub fn new(item: &CjSearchItem, imported_product_id: Option<String>) -> Self {
        Self {
            cj_product_id: item.cj_product_id.clone(),
            name: item.name.clone(),
            sku: item.sku.clone(),
            image: item.image.clone(),
            cost_cents: item.cost_cents,
            sell_price_cents: sell_price_cents(item.cost_cents),
            stock: item.stock,
            imported_product_id,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct CjVariantPreview {
    pub cj_variant_id: String,
    pub sku: String,
    pub name: String,
    pub attributes: BTreeMap<String, String>,
    pub cost_cents: i64,
    pub sell_price_cents: i64,
    pub stock: i64,
}

#[derive(Debug, Serialize)]
pub struct CjProductPreview {
    pub cj_product_id: String,
    pub name: String,
    pub sku: String,
    pub description: String,
    pub images: Vec<String>,
    pub cost_cents: Option<i64>,
    pub sell_price_cents: Option<i64>,
    pub stock: i64,
    pub variants: Vec<CjVariantPreview>,
    pub imported_product_id: Option<String>,
}

impl CjProductPreview {
    pub fn new(detail: &CjProductDetail, imported_product_id: Option<String>) -> Self {
        Self {
            cj_product_id: detail.cj_product_id.clone(),
            name: detail.name.clone(),
            sku: detail.sku.clone(),
            description: detail.description.clone(),
            images: detail.images.clone(),
            cost_cents: detail.cost_cents,
            sell_price_cents: detail.cost_cents.map(sell_price_cents),
            stock: detail.stock,
            variants: detail
                .variants
                .iter()
                .map(|v| CjVariantPreview {
                    cj_variant_id: v.cj_variant_id.clone(),
                    sku: v.sku.clone(),
                    name: v.name.clone(),
                    attributes: v.attributes.clone(),
                    cost_cents: v.cost_cents,
                    sell_price_cents: sell_price_cents(v.cost_cents),
                    stock: v.stock,
                })
                .collect(),
            imported_product_id,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ImportRequest {
    pub cj_product_id: String,
    pub category_id: String,
}

/// CJ connection state as exposed to the admin UI. The full API key
/// is NEVER in this shape — only whether one is stored and its
/// masked tail.
#[derive(Debug, Serialize)]
pub struct CjSettingsResponse {
    pub configured: bool,
    pub masked: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCjSettingsRequest {
    pub api_key: String,
}

#[derive(Debug, Serialize)]
pub struct SyncItemResult {
    pub product_id: String,
    pub name: String,
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct SyncAllResponse {
    pub total: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub results: Vec<SyncItemResult>,
}
