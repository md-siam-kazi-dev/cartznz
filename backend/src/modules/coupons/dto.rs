use serde::{Deserialize, Serialize};

use crate::common::pagination::PaginationParams;

use super::model::Coupon;

fn rfc3339(dt: mongodb::bson::DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

#[derive(Debug, Clone, Serialize)]
pub struct CouponResponse {
    pub id: String,
    pub code: String,
    pub description: String,
    pub discount_type: String,
    /// Percent (1–100) for `percentage`, cents for `fixed`.
    pub discount_value: i64,
    pub minimum_order_amount: Option<i64>,
    pub maximum_discount_amount: Option<i64>,
    pub usage_limit: Option<i64>,
    pub used_count: i64,
    pub per_user_limit: Option<i64>,
    pub starts_at: Option<String>,
    pub expires_at: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Coupon> for CouponResponse {
    fn from(c: &Coupon) -> Self {
        Self {
            id: c.id.map(|id| id.to_hex()).unwrap_or_default(),
            code: c.code.clone(),
            description: c.description.clone(),
            discount_type: c.discount_type.clone(),
            discount_value: c.discount_value,
            minimum_order_amount: c.minimum_order_amount,
            maximum_discount_amount: c.maximum_discount_amount,
            usage_limit: c.usage_limit,
            used_count: c.used_count,
            per_user_limit: c.per_user_limit,
            starts_at: c.starts_at.map(rfc3339),
            expires_at: c.expires_at.map(rfc3339),
            is_active: c.is_active,
            created_at: rfc3339(c.created_at),
            updated_at: rfc3339(c.updated_at),
        }
    }
}

/// Create payload. Dates are RFC 3339 strings.
#[derive(Debug, Deserialize)]
pub struct CreateCouponRequest {
    pub code: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(alias = "discountType")]
    pub discount_type: String,
    #[serde(alias = "discountValue")]
    pub discount_value: i64,
    #[serde(default, alias = "minimumOrderAmount")]
    pub minimum_order_amount: Option<i64>,
    #[serde(default, alias = "maximumDiscountAmount")]
    pub maximum_discount_amount: Option<i64>,
    #[serde(default, alias = "usageLimit")]
    pub usage_limit: Option<i64>,
    #[serde(default, alias = "perUserLimit")]
    pub per_user_limit: Option<i64>,
    #[serde(default, alias = "startsAt")]
    pub starts_at: Option<String>,
    #[serde(default, alias = "expiresAt")]
    pub expires_at: Option<String>,
    #[serde(default, alias = "isActive")]
    pub is_active: Option<bool>,
}

/// Patch payload: every field optional; only provided fields change.
#[derive(Debug, Deserialize)]
pub struct UpdateCouponRequest {
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default, alias = "discountType")]
    pub discount_type: Option<String>,
    #[serde(default, alias = "discountValue")]
    pub discount_value: Option<i64>,
    #[serde(default, alias = "minimumOrderAmount")]
    pub minimum_order_amount: Option<Option<i64>>,
    #[serde(default, alias = "maximumDiscountAmount")]
    pub maximum_discount_amount: Option<Option<i64>>,
    #[serde(default, alias = "usageLimit")]
    pub usage_limit: Option<Option<i64>>,
    #[serde(default, alias = "perUserLimit")]
    pub per_user_limit: Option<Option<i64>>,
    #[serde(default, alias = "startsAt")]
    pub starts_at: Option<Option<String>>,
    #[serde(default, alias = "expiresAt")]
    pub expires_at: Option<Option<String>>,
    #[serde(default, alias = "isActive")]
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct AdminCouponQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default, alias = "isActive")]
    pub is_active: Option<bool>,
    #[serde(default)]
    pub page: Option<u64>,
    #[serde(default)]
    pub limit: Option<u64>,
}

impl AdminCouponQuery {
    /// Pagination as the shared value type. `page`/`limit` are direct
    /// fields rather than a `#[serde(flatten)]` PaginationParams:
    /// serde_urlencoded cannot coerce numbers inside a flattened
    /// struct ("invalid type: string \"1\", expected u64"), which
    /// made every paginated admin request fail with 400.
    pub fn pagination(&self) -> PaginationParams {
        PaginationParams {
            page: self.page.unwrap_or(1),
            limit: self.limit.unwrap_or(20),
        }
    }
}
