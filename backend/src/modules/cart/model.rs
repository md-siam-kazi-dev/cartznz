use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

/// One line of a server cart. Only the reference and quantity are
/// stored — prices are ALWAYS recomputed from the product documents
/// when the cart is read (DATABASE.md section 8.2).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CartItem {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub product_id: ObjectId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<ObjectId>,
    pub quantity: i64,
    pub added_at: DateTime,
}

/// Server cart document — DATABASE.md section 8. One active cart per
/// authenticated user (unique index on `userId`).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cart {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub user_id: ObjectId,
    #[serde(default)]
    pub items: Vec<CartItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupon_code: Option<String>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

impl Cart {
    pub fn empty_for(user_id: ObjectId) -> Self {
        let now = DateTime::now();
        Self {
            id: None,
            user_id,
            items: Vec::new(),
            coupon_code: None,
            created_at: now,
            updated_at: now,
        }
    }
}
