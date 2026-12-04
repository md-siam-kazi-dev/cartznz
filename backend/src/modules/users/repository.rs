use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    Collection,
};

use crate::common::errors::AppResult;

use super::model::User;

#[derive(Clone)]
pub struct UserRepository {
    collection: Collection<User>,
}

impl UserRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<User>("users"),
        }
    }

    pub fn collection(&self) -> &Collection<User> {
        &self.collection
    }

    /// Every user document (Phase 6 analytics aggregations).
    pub async fn list_all(&self) -> AppResult<Vec<User>> {
        use futures_util::TryStreamExt;
        let cursor = self.collection.find(doc! {}).await?;
        Ok(cursor.try_collect().await?)
    }

    pub async fn find_by_email(&self, email: &str) -> AppResult<Option<User>> {
        Ok(self.collection.find_one(doc! { "email": email }).await?)
    }

    pub async fn find_by_id(&self, id: ObjectId) -> AppResult<Option<User>> {
        Ok(self.collection.find_one(doc! { "_id": id }).await?)
    }

    /// Batch lookup (admin order/customer views).
    pub async fn find_by_ids(&self, ids: &[ObjectId]) -> AppResult<Vec<User>> {
        use futures_util::TryStreamExt;
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let bson_ids: Vec<mongodb::bson::Bson> =
            ids.iter().map(|id| mongodb::bson::Bson::ObjectId(*id)).collect();
        let cursor = self
            .collection
            .find(doc! { "_id": { "$in": bson_ids } })
            .await?;
        Ok(cursor.try_collect().await?)
    }

    /// Ids of users whose name, email, or phone matches a regex
    /// pattern (already escaped by the caller). Used by the admin
    /// order search to resolve customer identities.
    pub async fn search_ids(&self, pattern: &str) -> AppResult<Vec<ObjectId>> {
        use futures_util::TryStreamExt;
        let filter = doc! {
            "$or": [
                { "name": { "$regex": pattern, "$options": "i" } },
                { "email": { "$regex": pattern, "$options": "i" } },
                { "phone": { "$regex": pattern, "$options": "i" } },
            ]
        };
        let cursor = self.collection.find(filter).await?;
        let users: Vec<User> = cursor.try_collect().await?;
        Ok(users.into_iter().filter_map(|u| u.id).collect())
    }

    /// Admin customer listing (Phase 5): filter built by the service
    /// (search, isActive), newest first, paginated.
    pub async fn list_admin(
        &self,
        filter: mongodb::bson::Document,
        skip: u64,
        limit: u64,
    ) -> AppResult<(Vec<User>, u64)> {
        use futures_util::TryStreamExt;
        use mongodb::options::FindOptions;
        let total = self.collection.count_documents(filter.clone()).await?;
        let options = FindOptions::builder()
            .sort(doc! { "createdAt": -1 })
            .skip(skip)
            .limit(limit as i64)
            .build();
        let cursor = self.collection.find(filter).with_options(options).await?;
        let items: Vec<User> = cursor.try_collect().await?;
        Ok((items, total))
    }

    pub async fn count_by_role(&self, role: &str) -> AppResult<u64> {
        Ok(self.collection.count_documents(doc! { "role": role }).await?)
    }

    /// Block/unblock a customer (Phase 5). Returns false when no user
    /// matched.
    pub async fn set_active(&self, id: ObjectId, is_active: bool) -> AppResult<bool> {
        let result = self
            .collection
            .update_one(
                doc! { "_id": id },
                doc! {
                    "$set": {
                        "isActive": is_active,
                        "updatedAt": DateTime::now(),
                    }
                },
            )
            .await?;
        Ok(result.matched_count > 0)
    }

    pub async fn insert(&self, user: &User) -> AppResult<ObjectId> {
        let result = self.collection.insert_one(user).await?;
        result
            .inserted_id
            .as_object_id()
            .ok_or_else(|| crate::common::errors::AppError::Internal("missing inserted id".into()))
    }

    pub async fn update_password(&self, id: ObjectId, password_hash: &str) -> AppResult<()> {
        self.collection
            .update_one(
                doc! { "_id": id },
                doc! { "$set": { "passwordHash": password_hash, "updatedAt": DateTime::now() } },
            )
            .await?;
        Ok(())
    }

    pub async fn touch_last_login(&self, id: ObjectId) -> AppResult<()> {
        self.collection
            .update_one(
                doc! { "_id": id },
                doc! { "$set": { "lastLoginAt": DateTime::now() } },
            )
            .await?;
        Ok(())
    }
}
