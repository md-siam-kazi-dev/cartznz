use mongodb::bson::oid::ObjectId;

use crate::{
    common::errors::{AppError, AppResult},
    modules::{
        cart::{dto::CartResponse, service::CartService},
        products::{dto::ProductResponse, repository::ProductRepository},
    },
};

use super::{dto::WishlistResponse, repository::WishlistRepository};

#[derive(Clone)]
pub struct WishlistService {
    wishlists: WishlistRepository,
    products: ProductRepository,
    db: mongodb::Database,
}

impl WishlistService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            wishlists: WishlistRepository::new(db),
            products: ProductRepository::new(db),
            db: db.clone(),
        }
    }

    fn parse_product_id(raw: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::Validation("product_id is not a valid id".into()))
    }

    pub async fn get(&self, user_id: ObjectId) -> AppResult<WishlistResponse> {
        let wishlist = self.wishlists.get_or_create(user_id).await?;
        let mut items = Vec::new();
        for product_id in &wishlist.product_ids {
            if let Some(product) = self.products.find_by_id(*product_id).await? {
                items.push(ProductResponse::from(&product));
            }
        }
        Ok(WishlistResponse {
            product_ids: wishlist
                .product_ids
                .iter()
                .map(|id| id.to_hex())
                .collect(),
            items,
        })
    }

    /// Idempotent add: adding the same product twice changes nothing.
    pub async fn add(&self, user_id: ObjectId, product_raw: &str) -> AppResult<WishlistResponse> {
        let product_id = Self::parse_product_id(product_raw)?;
        self.products
            .find_by_id(product_id)
            .await?
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))?;
        let mut wishlist = self.wishlists.get_or_create(user_id).await?;
        if !wishlist.product_ids.contains(&product_id) {
            wishlist.product_ids.push(product_id);
            self.wishlists.replace(&wishlist).await?;
        }
        self.get(user_id).await
    }

    pub async fn remove(
        &self,
        user_id: ObjectId,
        product_raw: &str,
    ) -> AppResult<WishlistResponse> {
        let product_id = Self::parse_product_id(product_raw)?;
        let mut wishlist = self.wishlists.get_or_create(user_id).await?;
        wishlist.product_ids.retain(|id| *id != product_id);
        self.wishlists.replace(&wishlist).await?;
        self.get(user_id).await
    }

    /// Move a wishlist product into the server cart (quantity 1, the
    /// default/first variant must be chosen on the product page for
    /// variant products — the cart add validates that and errors).
    pub async fn move_to_cart(
        &self,
        user_id: ObjectId,
        product_raw: &str,
    ) -> AppResult<CartResponse> {
        let product_id = Self::parse_product_id(product_raw)?;
        let cart_service = CartService::new(&self.db);
        let cart = cart_service
            .add_item(user_id, &product_id.to_hex(), None, 1)
            .await?;
        // Only remove from the wishlist once the cart add succeeded.
        let mut wishlist = self.wishlists.get_or_create(user_id).await?;
        wishlist.product_ids.retain(|id| *id != product_id);
        self.wishlists.replace(&wishlist).await?;
        Ok(cart)
    }
}
