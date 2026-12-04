use futures_util::TryStreamExt;
use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    options::FindOptions,
    Collection,
};

use crate::common::errors::AppResult;

use super::model::Address;

#[derive(Clone)]
pub struct AddressRepository {
    collection: Collection<Address>,
}

impl AddressRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<Address>("addresses"),
        }
    }

    /// All of a user's addresses, default first, then oldest first.
    pub async fn list_for_user(&self, user_id: ObjectId) -> AppResult<Vec<Address>> {
        let options = FindOptions::builder()
            .sort(doc! { "isDefault": -1, "createdAt": 1 })
            .build();
        let cursor = self
            .collection
            .find(doc! { "userId": user_id })
            .with_options(options)
            .await?;
        Ok(cursor.try_collect().await?)
    }

    /// Fetch one address owned by the user. Another user's address is
    /// indistinguishable from a missing one (404 at the API layer).
    pub async fn find_for_user(
        &self,
        user_id: ObjectId,
        address_id: ObjectId,
    ) -> AppResult<Option<Address>> {
        Ok(self
            .collection
            .find_one(doc! { "_id": address_id, "userId": user_id })
            .await?)
    }

    pub async fn count_for_user(&self, user_id: ObjectId) -> AppResult<u64> {
        Ok(self
            .collection
            .count_documents(doc! { "userId": user_id })
            .await?)
    }

    pub async fn insert(&self, address: &Address) -> AppResult<ObjectId> {
        let result = self.collection.insert_one(address).await?;
        result.inserted_id.as_object_id().ok_or_else(|| {
            crate::common::errors::AppError::Internal("missing inserted id".into())
        })
    }

    pub async fn replace(&self, address: &Address) -> AppResult<()> {
        let id = address.id.ok_or_else(|| {
            crate::common::errors::AppError::Internal("address has no id".into())
        })?;
        self.collection
            .replace_one(doc! { "_id": id, "userId": address.user_id }, address)
            .await?;
        Ok(())
    }

    pub async fn delete(&self, user_id: ObjectId, address_id: ObjectId) -> AppResult<bool> {
        let result = self
            .collection
            .delete_one(doc! { "_id": address_id, "userId": user_id })
            .await?;
        Ok(result.deleted_count == 1)
    }

    /// Clear the default flag on every address of the user.
    pub async fn unset_all_defaults(&self, user_id: ObjectId) -> AppResult<()> {
        self.collection
            .update_many(
                doc! { "userId": user_id, "isDefault": true },
                doc! { "$set": { "isDefault": false, "updatedAt": DateTime::now() } },
            )
            .await?;
        Ok(())
    }

    /// The oldest remaining address (used to promote a new default
    /// after the previous default is deleted).
    pub async fn oldest_for_user(&self, user_id: ObjectId) -> AppResult<Option<Address>> {
        let options = FindOptions::builder()
            .sort(doc! { "createdAt": 1 })
            .limit(1)
            .build();
        let mut cursor = self
            .collection
            .find(doc! { "userId": user_id })
            .with_options(options)
            .await?;
        Ok(cursor.try_next().await?)
    }
}
