use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

pub const STATUS_PENDING: &str = "pending";
pub const STATUS_PAID: &str = "paid";
pub const STATUS_FAILED: &str = "failed";
pub const STATUS_REFUNDED: &str = "refunded";
pub const STATUS_PARTIALLY_REFUNDED: &str = "partially_refunded";

/// Payment record — DATABASE.md section 12. One record per order in
/// Phase 4 (Stripe creates one PaymentIntent per order); the schema
/// allows several attempts per order for future retries.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub order_id: ObjectId,
    pub user_id: ObjectId,
    #[serde(default = "default_method")]
    pub payment_method: String,
    #[serde(default = "default_provider")]
    pub provider: String,
    /// The Stripe PaymentIntent id (`pi_...`), set once the intent is
    /// created.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_transaction_id: Option<String>,
    pub amount: i64,
    /// Total refunded so far, in cents (Phase 5 admin refunds). The
    /// refundable remainder is `amount - refunded_amount`.
    #[serde(default)]
    pub refunded_amount: i64,
    /// Stripe refund ids (`re_...`) in the order they were issued.
    #[serde(default)]
    pub refund_ids: Vec<String>,
    #[serde(default = "default_currency")]
    pub currency: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_at: Option<DateTime>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

fn default_method() -> String {
    "stripe_card".to_string()
}

fn default_provider() -> String {
    "stripe".to_string()
}

fn default_currency() -> String {
    "USD".to_string()
}
