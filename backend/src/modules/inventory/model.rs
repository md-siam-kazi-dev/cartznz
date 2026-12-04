use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

pub const MOVEMENT_ADJUSTMENT: &str = "adjustment";

/// Inventory movement record — DATABASE.md section 19. Every stock
/// adjustment writes one of these so stock history is auditable.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryMovement {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub product_id: ObjectId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<ObjectId>,
    #[serde(rename = "type")]
    pub movement_type: String,
    /// Signed quantity change that was applied.
    pub quantity: i64,
    pub previous_quantity: i64,
    pub new_quantity: i64,
    pub reason: String,
    pub created_by: ObjectId,
    pub created_at: DateTime,
}
