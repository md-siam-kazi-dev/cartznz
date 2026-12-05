use mongodb::bson::{oid::ObjectId, DateTime};
use serde::{Deserialize, Serialize};

/// The `key` of the single store-configuration document
/// (DATABASE.md section 18).
pub const STORE_KEY: &str = "store";

/// Store settings document — DATABASE.md section 18. One document in
/// the `settings` collection holds the whole store configuration
/// under `value`; only administrators may modify it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsDoc {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub key: String,
    pub value: StoreSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_by: Option<ObjectId>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
}

/// The store configuration itself. Monetary fields are integer USD
/// cents; the store is USD-only and sells to a global market.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreSettings {
    pub store_name: String,
    /// Always "USD" — enforced on update.
    pub currency: String,
    pub market: String,
    pub support_email: String,
    pub support_phone: Option<String>,
    pub shipping: ShippingSettings,
    pub tax: TaxSettings,
}

impl StoreSettings {
    /// The DATABASE.md section 18 defaults, served when no settings
    /// document has been saved yet.
    pub fn defaults() -> Self {
        Self {
            store_name: "Cartznz".to_string(),
            currency: "USD".to_string(),
            market: "Global".to_string(),
            support_email: "support@example.com".to_string(),
            support_phone: None,
            shipping: ShippingSettings {
                default_shipping_cost: 999,
                free_shipping_threshold: 7500,
            },
            tax: TaxSettings {
                enabled: false,
                rate: 0.0,
            },
        }
    }
}

impl Default for StoreSettings {
    fn default() -> Self {
        Self::defaults()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShippingSettings {
    /// Flat shipping charge in integer USD cents.
    pub default_shipping_cost: i64,
    /// Post-discount subtotal (cents) at or above which shipping is free.
    pub free_shipping_threshold: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaxSettings {
    pub enabled: bool,
    /// Percentage rate, 0–100 (e.g. 7.5 means 7.5%).
    pub rate: f64,
}
