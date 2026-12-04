use serde::{Deserialize, Serialize};

use super::model::InventoryMovement;

fn rfc3339(dt: mongodb::bson::DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

/// Adjust the stock of a product (or one variant of it).
/// Provide exactly one of `delta` (relative change) or `new_quantity`
/// (absolute set). `reason` is required and stored on the movement.
#[derive(Debug, Deserialize)]
pub struct AdjustInventoryRequest {
    #[serde(default)]
    pub variant_id: Option<String>,
    #[serde(default)]
    pub delta: Option<i64>,
    #[serde(default)]
    pub new_quantity: Option<i64>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct InventoryMovementResponse {
    pub id: String,
    pub product_id: String,
    pub variant_id: Option<String>,
    #[serde(rename = "type")]
    pub movement_type: String,
    pub quantity: i64,
    pub previous_quantity: i64,
    pub new_quantity: i64,
    pub reason: String,
    pub created_by: String,
    pub created_at: String,
}

impl From<&InventoryMovement> for InventoryMovementResponse {
    fn from(m: &InventoryMovement) -> Self {
        Self {
            id: m.id.map(|id| id.to_hex()).unwrap_or_default(),
            product_id: m.product_id.to_hex(),
            variant_id: m.variant_id.map(|id| id.to_hex()),
            movement_type: m.movement_type.clone(),
            quantity: m.quantity,
            previous_quantity: m.previous_quantity,
            new_quantity: m.new_quantity,
            reason: m.reason.clone(),
            created_by: m.created_by.to_hex(),
            created_at: rfc3339(m.created_at),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AdjustInventoryResponse {
    pub movement: InventoryMovementResponse,
    pub product_id: String,
    pub variant_id: Option<String>,
    pub previous_quantity: i64,
    pub new_quantity: i64,
}

/// Query for the admin inventory listing (Phase 5): `q` matches
/// product name or SKU; `low_stock_only` restricts to rows at or
/// below their threshold.
#[derive(Debug, Deserialize)]
pub struct InventoryListQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub low_stock_only: bool,
}

/// Query for the movement-history endpoint (Phase 5).
#[derive(Debug, Deserialize)]
pub struct MovementsQuery {
    #[serde(default, alias = "productId")]
    pub product_id: Option<String>,
    #[serde(default)]
    pub page: Option<u64>,
    #[serde(default)]
    pub limit: Option<u64>,
}

impl MovementsQuery {
    /// Pagination as the shared value type. `page`/`limit` are direct
    /// fields rather than a `#[serde(flatten)]` PaginationParams:
    /// serde_urlencoded cannot coerce numbers inside a flattened
    /// struct ("invalid type: string \"1\", expected u64"), which
    /// made every paginated admin request fail with 400.
    pub fn pagination(&self) -> crate::common::pagination::PaginationParams {
        crate::common::pagination::PaginationParams {
            page: self.page.unwrap_or(1),
            limit: self.limit.unwrap_or(20),
        }
    }
}

/// One row of the low-stock report: a product or a single variant whose
/// available stock is at or below its configured threshold.
#[derive(Debug, Clone, Serialize)]
pub struct LowStockEntry {
    pub product_id: String,
    pub product_name: String,
    pub product_slug: String,
    pub sku: String,
    pub variant_id: Option<String>,
    pub variant_name: Option<String>,
    pub quantity: i64,
    pub reserved: i64,
    pub available: i64,
    pub low_stock_threshold: i64,
}
