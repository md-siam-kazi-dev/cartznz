use futures_util::TryStreamExt;
use mongodb::{
    bson::{doc, oid::ObjectId, Document},
    options::FindOptions,
    Collection,
};

use crate::common::errors::AppResult;

use super::model::{Review, STATUS_APPROVED};

#[derive(Clone)]
pub struct ReviewRepository {
    collection: Collection<Review>,
}

impl ReviewRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<Review>("reviews"),
        }
    }

    pub async fn insert(&self, review: &Review) -> AppResult<ObjectId> {
        let result = self.collection.insert_one(review).await?;
        result.inserted_id.as_object_id().ok_or_else(|| {
            crate::common::errors::AppError::Internal("missing inserted id".into())
        })
    }

    pub async fn find_by_id(&self, id: ObjectId) -> AppResult<Option<Review>> {
        Ok(self.collection.find_one(doc! { "_id": id }).await?)
    }

    pub async fn find_by_product_user(
        &self,
        product_id: ObjectId,
        user_id: ObjectId,
    ) -> AppResult<Option<Review>> {
        Ok(self
            .collection
            .find_one(doc! { "productId": product_id, "userId": user_id })
            .await?)
    }

    pub async fn replace(&self, review: &Review) -> AppResult<()> {
        let id = review.id.unwrap_or_default();
        self.collection.replace_one(doc! { "_id": id }, review).await?;
        Ok(())
    }

    pub async fn delete(&self, id: ObjectId) -> AppResult<()> {
        self.collection.delete_one(doc! { "_id": id }).await?;
        Ok(())
    }

    async fn list(
        &self,
        filter: Document,
        skip: u64,
        limit: u64,
    ) -> AppResult<(Vec<Review>, u64)> {
        let total = self.collection.count_documents(filter.clone()).await?;
        let options = FindOptions::builder()
            .sort(doc! { "createdAt": -1 })
            .skip(skip)
            .limit(limit as i64)
            .build();
        let cursor = self.collection.find(filter).with_options(options).await?;
        let items: Vec<Review> = cursor.try_collect().await?;
        Ok((items, total))
    }

    /// Public listing: approved reviews only, newest first.
    pub async fn list_public(
        &self,
        product_id: ObjectId,
        skip: u64,
        limit: u64,
    ) -> AppResult<(Vec<Review>, u64)> {
        self.list(
            doc! { "productId": product_id, "status": STATUS_APPROVED },
            skip,
            limit,
        )
        .await
    }

    /// Admin moderation queue: filter built by the service.
    pub async fn list_admin(
        &self,
        filter: Document,
        skip: u64,
        limit: u64,
    ) -> AppResult<(Vec<Review>, u64)> {
        self.list(filter, skip, limit).await
    }

    /// Ratings of all approved reviews for a product — the input to
    /// the rating summary recompute.
    pub async fn approved_ratings(&self, product_id: ObjectId) -> AppResult<Vec<i64>> {
        let cursor = self
            .collection
            .find(doc! { "productId": product_id, "status": STATUS_APPROVED })
            .await?;
        let reviews: Vec<Review> = cursor.try_collect().await?;
        Ok(reviews.iter().map(|r| r.rating).collect())
    }
}
