use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

pub const STATUS_PENDING: &str = "pending";
pub const STATUS_APPROVED: &str = "approved";
pub const STATUS_REJECTED: &str = "rejected";
pub const STATUS_HIDDEN: &str = "hidden";

pub const REVIEW_STATUSES: [&str; 4] = [
    STATUS_PENDING,
    STATUS_APPROVED,
    STATUS_REJECTED,
    STATUS_HIDDEN,
];

/// A store reply to a review (DATABASE.md section 13). Always
/// rendered as an official store response in API consumers.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminResponse {
    pub message: String,
    pub responded_by: ObjectId,
    pub responded_at: DateTime,
}

/// Product review — DATABASE.md section 13. One review per user per
/// product (unique index on {productId, userId}); new reviews enter
/// moderation as `pending` and only `approved` reviews are public.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Review {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub product_id: ObjectId,
    pub user_id: ObjectId,
    /// The delivered order that verified the purchase.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_id: Option<ObjectId>,
    pub rating: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub comment: String,
    #[serde(default)]
    pub images: Vec<String>,
    #[serde(default)]
    pub is_verified_purchase: bool,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_response: Option<AdminResponse>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}
