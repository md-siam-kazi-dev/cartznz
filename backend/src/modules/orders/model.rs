use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

use crate::modules::addresses::model::ShippingAddress;

use super::pricing::Pricing;

pub const ORDER_PENDING: &str = "pending";
pub const ORDER_CONFIRMED: &str = "confirmed";
pub const ORDER_PROCESSING: &str = "processing";
pub const ORDER_SHIPPED: &str = "shipped";
pub const ORDER_DELIVERED: &str = "delivered";
pub const ORDER_CANCELLED: &str = "cancelled";
pub const ORDER_RETURNED: &str = "returned";
pub const ORDER_REFUNDED: &str = "refunded";

pub const PAYMENT_PENDING: &str = "pending";
pub const PAYMENT_PAID: &str = "paid";
pub const PAYMENT_FAILED: &str = "failed";
pub const PAYMENT_REFUNDED: &str = "refunded";
pub const PAYMENT_PARTIALLY_REFUNDED: &str = "partially_refunded";

/// Immutable snapshot of one purchased line — DATABASE.md section 11:
/// historical orders never change when a product is edited.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderItem {
    pub product_id: ObjectId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_id: Option<ObjectId>,
    pub name: String,
    pub sku: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant_name: Option<String>,
    pub unit_price: i64,
    pub quantity: i64,
    pub line_total: i64,
    /// Whether this line reserved tracked inventory at order time
    /// (needed to release/convert the reservation later).
    #[serde(default = "default_true")]
    pub track_inventory: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderCoupon {
    pub code: String,
    pub discount_amount: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShippingInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipped_at: Option<DateTime>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delivered_at: Option<DateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusHistoryEntry {
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed_by: Option<ObjectId>,
    pub note: String,
    pub created_at: DateTime,
}

/// Order document — DATABASE.md section 11.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Order {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub order_number: String,
    pub user_id: ObjectId,
    pub items: Vec<OrderItem>,
    pub pricing: Pricing,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coupon: Option<OrderCoupon>,
    pub shipping_address: ShippingAddress,
    #[serde(default = "default_payment_method")]
    pub payment_method: String,
    pub payment_status: String,
    pub order_status: String,
    #[serde(default)]
    pub shipping: ShippingInfo,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admin_note: Option<String>,
    /// Client-supplied Idempotency-Key header value; unique per user
    /// (index) so a retried checkout returns the original order.
    pub idempotency_key: String,
    #[serde(default)]
    pub status_history: Vec<StatusHistoryEntry>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

fn default_payment_method() -> String {
    "stripe_card".to_string()
}

/// Whether a customer may cancel this order themselves (PRD section
/// 10, Phase 4 rule): only a still-pending order whose payment has not
/// succeeded. Paid orders go through the admin refund flow (Phase 5).
pub fn can_cancel(order_status: &str, payment_status: &str) -> bool {
    order_status == ORDER_PENDING
        && (payment_status == PAYMENT_PENDING || payment_status == PAYMENT_FAILED)
}

/// Format an order number: CZ-YYYYMMDD-000001 (DATABASE.md section 11.5).
pub fn format_order_number(date: chrono::NaiveDate, sequence: i64) -> String {
    format!("CZ-{}-{:06}", date.format("%Y%m%d"), sequence)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_eligibility_matrix() {
        assert!(can_cancel(ORDER_PENDING, PAYMENT_PENDING));
        assert!(can_cancel(ORDER_PENDING, PAYMENT_FAILED));
        assert!(!can_cancel(ORDER_PENDING, PAYMENT_PAID));
        assert!(!can_cancel(ORDER_CONFIRMED, PAYMENT_PENDING));
        assert!(!can_cancel(ORDER_CANCELLED, PAYMENT_FAILED));
        assert!(!can_cancel(ORDER_SHIPPED, PAYMENT_PAID));
        assert!(!can_cancel(ORDER_DELIVERED, PAYMENT_PAID));
    }

    #[test]
    fn order_number_formatting() {
        let date = chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
        assert_eq!(format_order_number(date, 1), "CZ-20261203-000001");
        assert_eq!(format_order_number(date, 42), "CZ-20261203-000042");
        assert_eq!(format_order_number(date, 1_234_567), "CZ-20261203-1234567");
    }
}
