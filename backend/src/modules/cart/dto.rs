use serde::{Deserialize, Serialize};

/// A cart line enriched with current product data. Prices, names and
/// stock always come from the product documents at read time — never
/// from values the client sent or stored earlier.
#[derive(Debug, Clone, Serialize)]
pub struct CartItemResponse {
    pub item_id: String,
    pub product_id: String,
    pub slug: String,
    pub name: String,
    pub sku: String,
    pub image: Option<String>,
    pub variant_id: Option<String>,
    pub variant_name: Option<String>,
    pub unit_price: i64,
    pub quantity: i64,
    pub line_total: i64,
    /// Stock available for purchase right now (quantity - reserved), or
    /// null when the product does not track inventory.
    pub available_stock: Option<i64>,
    /// False when the product was archived/deactivated after the item
    /// was added; such lines are excluded from the subtotal and block
    /// checkout until removed.
    pub is_available: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CartResponse {
    pub id: Option<String>,
    pub items: Vec<CartItemResponse>,
    pub coupon_code: Option<String>,
    /// Discount the stored coupon currently yields, when it still
    /// validates; null when no coupon is stored or it no longer applies.
    pub coupon_discount: Option<i64>,
    pub subtotal: i64,
    pub item_count: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AddCartItemRequest {
    #[serde(alias = "productId")]
    pub product_id: String,
    #[serde(default, alias = "variantId")]
    pub variant_id: Option<String>,
    pub quantity: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateCartItemRequest {
    pub quantity: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MergeCartRequest {
    #[serde(default)]
    pub items: Vec<AddCartItemRequest>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApplyCouponRequest {
    pub code: String,
}
