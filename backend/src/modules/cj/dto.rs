//! API shapes for the CJ admin endpoints. These are the ONLY CJ
//! shapes the frontend ever sees: normalized, with CJ cost and the
//! computed selling price (cost + 50%) side by side. Raw CJ payloads
//! are never forwarded.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    fulfillment::CjFulfillment,
    mapping::{
        sell_price_cents, CjBalance, CjCategoryNode, CjFreightQuote, CjProductDetail,
        CjSearchItem, CjStockRow, CjVariantStock, CjWarehouse,
    },
};

fn rfc3339(dt: mongodb::bson::DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

#[derive(Debug, Deserialize)]
pub struct CjSearchQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub size: Option<u32>,
    /// Optional CJ category id filter (listV2's `categoryId`).
    #[serde(default)]
    pub category_id: Option<String>,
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
    pub fn category_id(&self) -> Option<String> {
        self.category_id
            .clone()
            .map(|c| c.trim().to_string())
            .filter(|c| !c.is_empty())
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

/// One node of CJ's category tree, as served to the admin UI.
#[derive(Debug, Serialize)]
pub struct CjCategoryNodeResponse {
    pub id: Option<String>,
    pub name: String,
    pub children: Vec<CjCategoryNodeResponse>,
}

impl From<&CjCategoryNode> for CjCategoryNodeResponse {
    fn from(node: &CjCategoryNode) -> Self {
        Self {
            id: node.id.clone(),
            name: node.name.clone(),
            children: node.children.iter().map(Self::from).collect(),
        }
    }
}

/// One CJ warehouse, as served to the admin UI.
#[derive(Debug, Serialize)]
pub struct CjWarehouseResponse {
    pub id: Option<String>,
    pub name: String,
    pub area_en: Option<String>,
    pub country_code: Option<String>,
    pub disabled: bool,
}

impl From<&CjWarehouse> for CjWarehouseResponse {
    fn from(warehouse: &CjWarehouse) -> Self {
        Self {
            id: warehouse.id.clone(),
            name: warehouse.name.clone(),
            area_en: warehouse.area_en.clone(),
            country_code: warehouse.country_code.clone(),
            disabled: warehouse.disabled,
        }
    }
}

/// Stock of one variant in one warehouse.
#[derive(Debug, Serialize)]
pub struct CjStockRowResponse {
    pub warehouse_name: Option<String>,
    pub country_code: Option<String>,
    pub total: i64,
    pub cj_inventory: i64,
    pub factory_inventory: i64,
    pub verified: Option<bool>,
}

impl From<&CjStockRow> for CjStockRowResponse {
    fn from(row: &CjStockRow) -> Self {
        Self {
            warehouse_name: row.warehouse_name.clone(),
            country_code: row.country_code.clone(),
            total: row.total,
            cj_inventory: row.cj_inventory,
            factory_inventory: row.factory_inventory,
            verified: row.verified,
        }
    }
}

/// One imported product variant with its CJ warehouse stock rows.
/// Name/SKU come from the local product; quantities come from CJ.
#[derive(Debug, Serialize)]
pub struct CjVariantStockResponse {
    pub cj_variant_id: String,
    pub sku: String,
    pub name: String,
    pub total: i64,
    pub warehouses: Vec<CjStockRowResponse>,
}

impl CjVariantStockResponse {
    pub fn new(stock: &CjVariantStock, sku: String, name: String) -> Self {
        Self {
            cj_variant_id: stock.cj_variant_id.clone(),
            sku,
            name,
            total: stock.total,
            warehouses: stock.rows.iter().map(CjStockRowResponse::from).collect(),
        }
    }
}

/// Live CJ stock for one imported product (per variant, per
/// warehouse), from a single getInventoryByPid call.
#[derive(Debug, Serialize)]
pub struct CjProductStockResponse {
    pub product_id: String,
    pub cj_product_id: String,
    pub name: String,
    pub total: i64,
    pub variants: Vec<CjVariantStockResponse>,
}

// ---------------------------------------------------------------------------
// Order fulfillment (Batch B)
// ---------------------------------------------------------------------------

/// Freight quote request. The destination always comes from the
/// order's shipping address; only the origin is optional (CJ's main
/// warehouses are in China, hence the CN default in the service).
#[derive(Debug, Deserialize)]
pub struct FreightQuoteRequest {
    #[serde(default)]
    pub start_country_code: Option<String>,
}

/// Create-order request: the admin picks one of the quoted
/// logistics options; `freight_cents` is that quote's total postage,
/// stored on the fulfillment record for reference. `sandbox` asks
/// CJ for a test order (no real stock or money movement).
#[derive(Debug, Deserialize)]
pub struct CreateCjOrderRequest {
    pub logistics_name: String,
    #[serde(default)]
    pub sandbox: bool,
    #[serde(default)]
    pub freight_cents: Option<i64>,
}

/// One CJ freight option, money in integer cents.
#[derive(Debug, Serialize)]
pub struct CjFreightQuoteResponse {
    pub logistics_name: String,
    pub price_cents: i64,
    pub taxes_cents: i64,
    pub total_postage_cents: i64,
    pub aging: Option<String>,
}

impl From<&CjFreightQuote> for CjFreightQuoteResponse {
    fn from(quote: &CjFreightQuote) -> Self {
        Self {
            logistics_name: quote.logistics_name.clone(),
            price_cents: quote.price_cents,
            taxes_cents: quote.taxes_cents,
            total_postage_cents: quote.total_postage_cents,
            aging: quote.aging.clone(),
        }
    }
}

/// CJ wallet balance, money in integer cents.
#[derive(Debug, Serialize)]
pub struct CjBalanceResponse {
    pub amount_cents: i64,
    pub no_withdrawal_cents: i64,
    pub freeze_cents: i64,
}

impl From<&CjBalance> for CjBalanceResponse {
    fn from(balance: &CjBalance) -> Self {
        Self {
            amount_cents: balance.amount_cents,
            no_withdrawal_cents: balance.no_withdrawal_cents,
            freeze_cents: balance.freeze_cents,
        }
    }
}

/// One order's CJ fulfillment record, as served to the admin UI.
#[derive(Debug, Serialize)]
pub struct CjFulfillmentResponse {
    pub order_id: String,
    pub cj_order_id: Option<String>,
    pub cj_order_code: Option<String>,
    pub status: String,
    pub logistics_name: Option<String>,
    pub freight_cents: i64,
    pub cj_total_cents: Option<i64>,
    pub tracking_number: Option<String>,
    pub sandbox: bool,
    pub last_error: Option<String>,
    pub last_synced_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&CjFulfillment> for CjFulfillmentResponse {
    fn from(record: &CjFulfillment) -> Self {
        Self {
            order_id: record.order_id.to_hex(),
            cj_order_id: record.cj_order_id.clone(),
            cj_order_code: record.cj_order_code.clone(),
            status: record.status.clone(),
            logistics_name: record.logistics_name.clone(),
            freight_cents: record.freight_cents,
            cj_total_cents: record.cj_total_cents,
            tracking_number: record.tracking_number.clone(),
            sandbox: record.sandbox,
            last_error: record.last_error.clone(),
            last_synced_at: record.last_synced_at.map(rfc3339),
            created_at: rfc3339(record.created_at),
            updated_at: rfc3339(record.updated_at),
        }
    }
}

/// The fulfillment panel's initial payload: whether the order has
/// CJ-linked items at all (the panel renders only then), the stored
/// record if one exists, and the live CJ balance for display
/// (`None` when CJ is not connected or the lookup failed — the
/// panel must still render).
#[derive(Debug, Serialize)]
pub struct CjFulfillmentViewResponse {
    pub configured: bool,
    pub has_cj_items: bool,
    pub fulfillment: Option<CjFulfillmentResponse>,
    pub balance: Option<CjBalanceResponse>,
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
