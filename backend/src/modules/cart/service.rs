use mongodb::bson::{oid::ObjectId, DateTime};

use crate::{
    common::errors::{AppError, AppResult},
    modules::{
        coupons::{model::normalize_code, service::CouponService},
        orders::pricing,
        products::{
            model::{Product, ProductVariant, STATUS_ACTIVE},
            repository::ProductRepository,
        },
    },
};

use super::{
    dto::{CartItemResponse, CartResponse},
    model::{Cart, CartItem},
    repository::CartRepository,
};

/// A cart line fully validated against current product state — the
/// input the order flow prices and reserves against.
#[derive(Debug, Clone)]
pub struct CheckoutLine {
    pub product_id: ObjectId,
    pub variant_id: Option<ObjectId>,
    pub name: String,
    pub sku: String,
    pub image: Option<String>,
    pub variant_name: Option<String>,
    pub unit_price: i64,
    pub quantity: i64,
    pub track_inventory: bool,
}

struct EnrichedLine {
    item: CartItem,
    product: Option<Product>,
    variant: Option<ProductVariant>,
    unit_price: i64,
    available_stock: Option<i64>,
    is_available: bool,
}

#[derive(Clone)]
pub struct CartService {
    carts: CartRepository,
    products: ProductRepository,
    coupons: CouponService,
    db: mongodb::Database,
}

impl CartService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            carts: CartRepository::new(db),
            products: ProductRepository::new(db),
            coupons: CouponService::new(db),
            db: db.clone(),
        }
    }

    pub fn repository(&self) -> &CartRepository {
        &self.carts
    }

    fn parse_id(raw: &str, field: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::Validation(format!("{field} is not a valid id")))
    }

    // -----------------------------------------------------------------
    // Enrichment
    // -----------------------------------------------------------------

    async fn enrich(&self, cart: &Cart) -> AppResult<Vec<EnrichedLine>> {
        let mut lines = Vec::with_capacity(cart.items.len());
        for item in &cart.items {
            let product = self.products.find_by_id(item.product_id).await?;
            let Some(product) = product else {
                lines.push(EnrichedLine {
                    item: item.clone(),
                    product: None,
                    variant: None,
                    unit_price: 0,
                    available_stock: None,
                    is_available: false,
                });
                continue;
            };
            let variant = item.variant_id.and_then(|vid| {
                product.variants.iter().find(|v| v.id == vid).cloned()
            });
            let variant_missing = item.variant_id.is_some() && variant.is_none();
            let (unit_price, available_stock, purchasable) = match &variant {
                Some(v) => (
                    v.price,
                    tracked_available(v.inventory.quantity, v.inventory.reserved, v.inventory.track_inventory),
                    v.is_active,
                ),
                None if product.has_variants => (product.price, None, false),
                None => (
                    product.price,
                    tracked_available(
                        product.inventory.quantity,
                        product.inventory.reserved,
                        product.inventory.track_inventory,
                    ),
                    true,
                ),
            };
            let is_available =
                product.status == STATUS_ACTIVE && purchasable && !variant_missing;
            lines.push(EnrichedLine {
                item: item.clone(),
                product: Some(product),
                variant,
                unit_price,
                available_stock,
                is_available,
            });
        }
        Ok(lines)
    }

    /// The public cart view: enriched lines + subtotal of the available
    /// lines + the stored coupon's current discount (when it still
    /// validates).
    pub async fn cart_response(&self, user_id: ObjectId) -> AppResult<CartResponse> {
        let cart = self.carts.get_or_create(user_id).await?;
        self.response_for(&cart).await
    }

    pub async fn response_for(&self, cart: &Cart) -> AppResult<CartResponse> {
        let lines = self.enrich(cart).await?;
        let mut subtotal: i64 = 0;
        let mut item_count: i64 = 0;
        let mut items = Vec::with_capacity(lines.len());
        for line in &lines {
            let line_total = if line.is_available {
                line.unit_price * line.item.quantity
            } else {
                0
            };
            if line.is_available {
                subtotal += line_total;
                item_count += line.item.quantity;
            }
            let product = line.product.as_ref();
            items.push(CartItemResponse {
                item_id: line.item.id.to_hex(),
                product_id: line.item.product_id.to_hex(),
                slug: product.map(|p| p.slug.clone()).unwrap_or_default(),
                name: product.map(|p| p.name.clone()).unwrap_or_default(),
                sku: match &line.variant {
                    Some(v) => v.sku.clone(),
                    None => product.map(|p| p.sku.clone()).unwrap_or_default(),
                },
                image: product.and_then(|p| {
                    p.images
                        .iter()
                        .find(|i| i.is_primary)
                        .or_else(|| p.images.first())
                        .map(|i| i.url.clone())
                }),
                variant_id: line.item.variant_id.map(|id| id.to_hex()),
                variant_name: line.variant.as_ref().map(|v| v.name.clone()),
                unit_price: line.unit_price,
                quantity: line.item.quantity,
                line_total,
                available_stock: line.available_stock,
                is_available: line.is_available,
            });
        }

        let coupon_discount = match &cart.coupon_code {
            Some(code) if subtotal > 0 => {
                match self
                    .coupons
                    .validate_for_subtotal(code, cart.user_id, subtotal)
                    .await
                {
                    Ok(coupon) => pricing::compute_discount(&coupon, subtotal).ok(),
                    Err(_) => None,
                }
            }
            _ => None,
        };

        Ok(CartResponse {
            id: cart.id.map(|id| id.to_hex()),
            items,
            coupon_code: cart.coupon_code.clone(),
            coupon_discount,
            subtotal,
            item_count,
        })
    }

    // -----------------------------------------------------------------
    // Validation shared by add / merge / checkout
    // -----------------------------------------------------------------

    /// Resolve and validate a product+variant selection. Returns the
    /// product, the variant (when the product has variants), and the
    /// currently available stock (None = inventory not tracked).
    async fn resolve_selection(
        &self,
        product_id: ObjectId,
        variant_id: Option<ObjectId>,
    ) -> AppResult<(Product, Option<ProductVariant>, Option<i64>)> {
        let product = self
            .products
            .find_by_id(product_id)
            .await?
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))?;
        if product.status != STATUS_ACTIVE {
            return Err(AppError::Validation(
                "this product is not available for purchase".into(),
            ));
        }
        if product.has_variants {
            let vid = variant_id.ok_or_else(|| {
                AppError::Validation("variant_id is required for this product".into())
            })?;
            let variant = product
                .variants
                .iter()
                .find(|v| v.id == vid)
                .cloned()
                .ok_or_else(|| {
                    AppError::Validation("variant does not belong to this product".into())
                })?;
            if !variant.is_active {
                return Err(AppError::Validation(
                    "this variant is not available for purchase".into(),
                ));
            }
            let available = tracked_available(
                variant.inventory.quantity,
                variant.inventory.reserved,
                variant.inventory.track_inventory,
            );
            Ok((product, Some(variant), available))
        } else {
            if variant_id.is_some() {
                return Err(AppError::Validation(
                    "this product does not have variants".into(),
                ));
            }
            let available = tracked_available(
                product.inventory.quantity,
                product.inventory.reserved,
                product.inventory.track_inventory,
            );
            Ok((product, None, available))
        }
    }

    fn check_stock(
        product_name: &str,
        available: Option<i64>,
        already_in_cart: i64,
        requested: i64,
    ) -> AppResult<()> {
        if let Some(available) = available {
            if already_in_cart + requested > available {
                return Err(AppError::InsufficientStock(format!(
                    "only {} available for {}",
                    available.max(0),
                    product_name
                )));
            }
        }
        Ok(())
    }

    // -----------------------------------------------------------------
    // Mutations
    // -----------------------------------------------------------------

    pub async fn add_item(
        &self,
        user_id: ObjectId,
        product_id_raw: &str,
        variant_id_raw: Option<&str>,
        quantity: i64,
    ) -> AppResult<CartResponse> {
        if quantity < 1 {
            return Err(AppError::Validation("quantity must be at least 1".into()));
        }
        let product_id = Self::parse_id(product_id_raw, "product_id")?;
        let variant_id = variant_id_raw
            .map(|raw| Self::parse_id(raw, "variant_id"))
            .transpose()?;
        let (product, _variant, available) = self.resolve_selection(product_id, variant_id).await?;

        let mut cart = self.carts.get_or_create(user_id).await?;
        let existing_qty = cart
            .items
            .iter()
            .find(|i| i.product_id == product_id && i.variant_id == variant_id)
            .map(|i| i.quantity)
            .unwrap_or(0);
        Self::check_stock(&product.name, available, existing_qty, quantity)?;

        if let Some(item) = cart
            .items
            .iter_mut()
            .find(|i| i.product_id == product_id && i.variant_id == variant_id)
        {
            item.quantity += quantity;
        } else {
            cart.items.push(CartItem {
                id: ObjectId::new(),
                product_id,
                variant_id,
                quantity,
                added_at: DateTime::now(),
            });
        }
        self.carts.replace(&cart).await?;
        self.response_for(&cart).await
    }

    pub async fn update_item_quantity(
        &self,
        user_id: ObjectId,
        item_id_raw: &str,
        quantity: i64,
    ) -> AppResult<CartResponse> {
        if quantity < 1 {
            return Err(AppError::Validation(
                "quantity must be at least 1; use DELETE to remove an item".into(),
            ));
        }
        let item_id = Self::parse_id(item_id_raw, "item_id")?;
        let mut cart = self.carts.get_or_create(user_id).await?;
        let item = cart
            .items
            .iter()
            .find(|i| i.id == item_id)
            .cloned()
            .ok_or_else(|| AppError::NotFound("cart item not found".to_string()))?;
        let (product, _v, available) = self
            .resolve_selection(item.product_id, item.variant_id)
            .await?;
        Self::check_stock(&product.name, available, 0, quantity)?;
        if let Some(stored) = cart.items.iter_mut().find(|i| i.id == item_id) {
            stored.quantity = quantity;
        }
        self.carts.replace(&cart).await?;
        self.response_for(&cart).await
    }

    pub async fn remove_item(
        &self,
        user_id: ObjectId,
        item_id_raw: &str,
    ) -> AppResult<CartResponse> {
        let item_id = Self::parse_id(item_id_raw, "item_id")?;
        let mut cart = self.carts.get_or_create(user_id).await?;
        let before = cart.items.len();
        cart.items.retain(|i| i.id != item_id);
        if cart.items.len() == before {
            return Err(AppError::NotFound("cart item not found".to_string()));
        }
        self.carts.replace(&cart).await?;
        self.response_for(&cart).await
    }

    pub async fn clear(&self, user_id: ObjectId) -> AppResult<CartResponse> {
        let mut cart = self.carts.get_or_create(user_id).await?;
        cart.items.clear();
        cart.coupon_code = None;
        self.carts.replace(&cart).await?;
        self.response_for(&cart).await
    }

    /// Merge a guest (local) cart into the server cart after login.
    /// Quantities are summed and capped at available stock; lines that
    /// are no longer purchasable are skipped silently — a merge must
    /// never fail the login flow.
    pub async fn merge_guest_items(
        &self,
        user_id: ObjectId,
        incoming: Vec<(String, Option<String>, i64)>,
    ) -> AppResult<CartResponse> {
        let mut cart = self.carts.get_or_create(user_id).await?;
        for (product_raw, variant_raw, quantity) in incoming {
            if quantity < 1 {
                continue;
            }
            let Ok(product_id) = Self::parse_id(&product_raw, "product_id") else {
                continue;
            };
            let variant_id = variant_raw
                .as_deref()
                .and_then(|raw| Self::parse_id(raw, "variant_id").ok());
            if variant_raw.is_some() && variant_id.is_none() {
                continue;
            }
            let Ok((_product, _v, available)) =
                self.resolve_selection(product_id, variant_id).await
            else {
                continue;
            };
            let existing_qty = cart
                .items
                .iter()
                .find(|i| i.product_id == product_id && i.variant_id == variant_id)
                .map(|i| i.quantity)
                .unwrap_or(0);
            let mut merged = existing_qty + quantity;
            if let Some(available) = available {
                merged = merged.min(available.max(0));
            }
            if merged <= 0 {
                continue;
            }
            if let Some(item) = cart
                .items
                .iter_mut()
                .find(|i| i.product_id == product_id && i.variant_id == variant_id)
            {
                item.quantity = merged;
            } else {
                cart.items.push(CartItem {
                    id: ObjectId::new(),
                    product_id,
                    variant_id,
                    quantity: merged,
                    added_at: DateTime::now(),
                });
            }
        }
        self.carts.replace(&cart).await?;
        self.response_for(&cart).await
    }

    // -----------------------------------------------------------------
    // Coupons
    // -----------------------------------------------------------------

    pub async fn apply_coupon(
        &self,
        user_id: ObjectId,
        code: &str,
    ) -> AppResult<CartResponse> {
        let mut cart = self.carts.get_or_create(user_id).await?;
        let response = self.response_for(&cart).await?;
        if response.subtotal <= 0 {
            return Err(AppError::Validation(
                "add items to your cart before applying a coupon".into(),
            ));
        }
        let coupon = self
            .coupons
            .validate_for_subtotal(code, user_id, response.subtotal)
            .await?;
        // Confirm the coupon actually yields a discount at this subtotal.
        pricing::compute_discount(&coupon, response.subtotal)?;
        cart.coupon_code = Some(normalize_code(code));
        self.carts.replace(&cart).await?;
        self.response_for(&cart).await
    }

    pub async fn remove_coupon(&self, user_id: ObjectId) -> AppResult<CartResponse> {
        let mut cart = self.carts.get_or_create(user_id).await?;
        cart.coupon_code = None;
        self.carts.replace(&cart).await?;
        self.response_for(&cart).await
    }

    // -----------------------------------------------------------------
    // Checkout support (used by the orders module)
    // -----------------------------------------------------------------

    /// Load the user's cart document (empty cart when none exists).
    pub async fn load_cart(&self, user_id: ObjectId) -> AppResult<Cart> {
        Ok(self
            .carts
            .find_for_user(user_id)
            .await?
            .unwrap_or_else(|| Cart::empty_for(user_id)))
    }

    /// Validate every stored line against current product state for
    /// checkout. Any unavailable or under-stocked line fails the whole
    /// checkout — orders are never created from stale carts.
    pub async fn validate_for_checkout(&self, cart: &Cart) -> AppResult<Vec<CheckoutLine>> {
        if cart.items.is_empty() {
            return Err(AppError::Validation("your cart is empty".into()));
        }
        let lines = self.enrich(cart).await?;
        let mut validated = Vec::with_capacity(lines.len());
        for line in &lines {
            let product = line.product.as_ref().ok_or_else(|| {
                AppError::Validation("a product in your cart no longer exists".into())
            })?;
            if !line.is_available {
                return Err(AppError::Validation(format!(
                    "{} is no longer available; remove it from your cart",
                    product.name
                )));
            }
            if let Some(available) = line.available_stock {
                if line.item.quantity > available {
                    return Err(AppError::InsufficientStock(format!(
                        "only {} available for {}",
                        available.max(0),
                        product.name
                    )));
                }
            }
            let (sku, track_inventory) = match &line.variant {
                Some(v) => (v.sku.clone(), v.inventory.track_inventory),
                None => (product.sku.clone(), product.inventory.track_inventory),
            };
            validated.push(CheckoutLine {
                product_id: line.item.product_id,
                variant_id: line.item.variant_id,
                name: product.name.clone(),
                sku,
                image: product
                    .images
                    .iter()
                    .find(|i| i.is_primary)
                    .or_else(|| product.images.first())
                    .map(|i| i.url.clone()),
                variant_name: line.variant.as_ref().map(|v| v.name.clone()),
                unit_price: line.unit_price,
                quantity: line.item.quantity,
                track_inventory,
            });
        }
        Ok(validated)
    }

    pub async fn clear_after_checkout(&self, user_id: ObjectId) -> AppResult<()> {
        let mut cart = self.carts.get_or_create(user_id).await?;
        cart.items.clear();
        cart.coupon_code = None;
        self.carts.replace(&cart).await?;
        Ok(())
    }

    pub fn db(&self) -> &mongodb::Database {
        &self.db
    }
}

/// Available stock for a tracked inventory bucket, or None when
/// inventory is not tracked (unlimited).
pub fn tracked_available(quantity: i64, reserved: i64, track_inventory: bool) -> Option<i64> {
    if track_inventory {
        Some(quantity - reserved)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracked_available_math() {
        assert_eq!(tracked_available(10, 3, true), Some(7));
        assert_eq!(tracked_available(10, 3, false), None);
        assert_eq!(tracked_available(0, 0, true), Some(0));
    }

    #[test]
    fn stock_check_allows_untracked_and_within_stock() {
        assert!(CartService::check_stock("Mug", None, 0, 999).is_ok());
        assert!(CartService::check_stock("Mug", Some(5), 2, 3).is_ok());
    }

    #[test]
    fn stock_check_rejects_over_stock_with_422_code() {
        let err = CartService::check_stock("Mug", Some(5), 4, 2).unwrap_err();
        assert!(matches!(err, AppError::InsufficientStock(_)));
        assert_eq!(err.code(), "INSUFFICIENT_STOCK");
        assert_eq!(err.status(), axum::http::StatusCode::UNPROCESSABLE_ENTITY);
        assert!(err.to_string().contains("Mug"));
    }
}
