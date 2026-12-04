use serde::{Deserialize, Serialize};

use crate::modules::products::dto::ProductResponse;

/// Wishlist view: the stored product ids plus the enriched product
/// summaries for ids that still resolve to a product.
#[derive(Debug, Clone, Serialize)]
pub struct WishlistResponse {
    pub product_ids: Vec<String>,
    pub items: Vec<ProductResponse>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AddWishlistRequest {
    #[serde(alias = "productId")]
    pub product_id: String,
}
