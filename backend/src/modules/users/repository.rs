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

    pub async fn find_by_email(&self, email: &str) -> AppResult<Option<User>> {
        Ok(self.collection.find_one(doc! { "email": email }).await?)
    }

    pub async fn find_by_id(&self, id: ObjectId) -> AppResult<Option<User>> {
        Ok(self.collection.find_one(doc! { "_id": id }).await?)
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
