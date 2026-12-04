use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    Collection,
};

use crate::common::errors::AppResult;

use super::model::Cart;

#[derive(Clone)]
pub struct CartRepository {
    collection: Collection<Cart>,
}

impl CartRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<Cart>("carts"),
        }
    }

    /// Every cart document (Phase 6 cart-insight aggregations).
    pub async fn list_all(&self) -> AppResult<Vec<Cart>> {
        use futures_util::TryStreamExt;
        let cursor = self.collection.find(doc! {}).await?;
        Ok(cursor.try_collect().await?)
    }

    pub async fn find_for_user(&self, user_id: ObjectId) -> AppResult<Option<Cart>> {
        Ok(self.collection.find_one(doc! { "userId": user_id }).await?)
    }

    /// Get the user's cart, creating the empty document on first use.
    pub async fn get_or_create(&self, user_id: ObjectId) -> AppResult<Cart> {
        if let Some(cart) = self.find_for_user(user_id).await? {
            return Ok(cart);
        }
        let cart = Cart::empty_for(user_id);
        match self.collection.insert_one(&cart).await {
            Ok(result) => {
                let mut stored = cart;
                stored.id = result.inserted_id.as_object_id();
                Ok(stored)
            }
            // A concurrent request created it first (unique userId index).
            Err(_) => self
                .find_for_user(user_id)
                .await?
                .ok_or_else(|| {
                    crate::common::errors::AppError::Internal("cart creation failed".into())
                }),
        }
    }

    pub async fn replace(&self, cart: &Cart) -> AppResult<()> {
        let id = cart.id.ok_or_else(|| {
            crate::common::errors::AppError::Internal("cart has no id".into())
        })?;
        let mut updated = cart.clone();
        updated.updated_at = DateTime::now();
        self.collection
            .replace_one(doc! { "_id": id, "userId": cart.user_id }, &updated)
            .await?;
        Ok(())
    }
}
