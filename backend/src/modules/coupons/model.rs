use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

pub const TYPE_PERCENTAGE: &str = "percentage";
pub const TYPE_FIXED: &str = "fixed";

/// Coupon document — DATABASE.md section 14. Monetary fields are
/// integer USD cents; `discount_value` is a whole percent for
/// `percentage` coupons and integer cents for `fixed` coupons.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Coupon {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub code: String,
    #[serde(default)]
    pub description: String,
    pub discount_type: String,
    pub discount_value: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub minimum_order_amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maximum_discount_amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usage_limit: Option<i64>,
    #[serde(default)]
    pub used_count: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_user_limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts_at: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<DateTime>,
    #[serde(default = "default_true")]
    pub is_active: bool,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

fn default_true() -> bool {
    true
}

/// Coupon codes are stored and compared uppercase, trimmed.
pub fn normalize_code(code: &str) -> String {
    code.trim().to_uppercase()
}

/// One customer's redemption of a coupon for one order — DATABASE.md
/// section 20. Used to enforce per-user limits and to restore usage
/// when an order is cancelled or its payment fails.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CouponRedemption {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub coupon_id: ObjectId,
    pub user_id: ObjectId,
    pub order_id: ObjectId,
    pub discount_amount: i64,
    pub created_at: DateTime,
}
