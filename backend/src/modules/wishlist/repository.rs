use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    Collection,
};

use crate::common::errors::AppResult;

use super::model::Wishlist;

#[derive(Clone)]
pub struct WishlistRepository {
    collection: Collection<Wishlist>,
}

impl WishlistRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<Wishlist>("wishlists"),
        }
    }

    pub async fn find_for_user(&self, user_id: ObjectId) -> AppResult<Option<Wishlist>> {
        Ok(self.collection.find_one(doc! { "userId": user_id }).await?)
    }

    pub async fn get_or_create(&self, user_id: ObjectId) -> AppResult<Wishlist> {
        if let Some(wishlist) = self.find_for_user(user_id).await? {
            return Ok(wishlist);
        }
        let wishlist = Wishlist::empty_for(user_id);
        match self.collection.insert_one(&wishlist).await {
            Ok(result) => {
                let mut stored = wishlist;
                stored.id = result.inserted_id.as_object_id();
                Ok(stored)
            }
            Err(_) => self.find_for_user(user_id).await?.ok_or_else(|| {
                crate::common::errors::AppError::Internal("wishlist creation failed".into())
            }),
        }
    }

    pub async fn replace(&self, wishlist: &Wishlist) -> AppResult<()> {
        let id = wishlist.id.ok_or_else(|| {
            crate::common::errors::AppError::Internal("wishlist has no id".into())
        })?;
        let mut updated = wishlist.clone();
        updated.updated_at = DateTime::now();
        self.collection
            .replace_one(doc! { "_id": id, "userId": wishlist.user_id }, &updated)
            .await?;
        Ok(())
    }
}
