use futures_util::TryStreamExt;
use mongodb::{
    bson::{doc, oid::ObjectId},
    options::FindOptions,
    Collection,
};

use crate::common::errors::AppResult;

use super::model::Category;

#[derive(Clone)]
pub struct CategoryRepository {
    collection: Collection<Category>,
    db: mongodb::Database,
}

impl CategoryRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<Category>("categories"),
            db: db.clone(),
        }
    }

    pub fn collection(&self) -> &Collection<Category> {
        &self.collection
    }

    pub async fn list(&self, active_only: bool) -> AppResult<Vec<Category>> {
        let filter = if active_only {
            doc! { "isActive": true }
        } else {
            doc! {}
        };
        let options = FindOptions::builder()
            .sort(doc! { "sortOrder": 1, "name": 1 })
            .build();
        let cursor = self.collection.find(filter).with_options(options).await?;
        Ok(cursor.try_collect().await?)
    }

    pub async fn find_by_id(&self, id: ObjectId) -> AppResult<Option<Category>> {
        Ok(self.collection.find_one(doc! { "_id": id }).await?)
    }

    pub async fn find_by_slug(&self, slug: &str, active_only: bool) -> AppResult<Option<Category>> {
        let mut filter = doc! { "slug": slug };
        if active_only {
            filter.insert("isActive", true);
        }
        Ok(self.collection.find_one(filter).await?)
    }

    pub async fn slug_exists(&self, slug: &str, exclude: Option<ObjectId>) -> AppResult<bool> {
        let mut filter = doc! { "slug": slug };
        if let Some(id) = exclude {
            filter.insert("_id", doc! { "$ne": id });
        }
        Ok(self.collection.count_documents(filter).await? > 0)
    }

    pub async fn insert(&self, category: &Category) -> AppResult<ObjectId> {
        let result = self.collection.insert_one(category).await?;
        result
            .inserted_id
            .as_object_id()
            .ok_or_else(|| crate::common::errors::AppError::Internal("missing inserted id".into()))
    }

    pub async fn replace(&self, category: &Category) -> AppResult<()> {
        let id = category
            .id
            .ok_or_else(|| crate::common::errors::AppError::Internal("category has no id".into()))?;
        self.collection
            .replace_one(doc! { "_id": id }, category)
            .await?;
        Ok(())
    }

    pub async fn delete(&self, id: ObjectId) -> AppResult<()> {
        self.collection.delete_one(doc! { "_id": id }).await?;
        Ok(())
    }

    pub async fn count_children(&self, parent_id: ObjectId) -> AppResult<u64> {
        Ok(self
            .collection
            .count_documents(doc! { "parentId": parent_id })
            .await?)
    }

    pub async fn count_products(&self, category_id: ObjectId) -> AppResult<u64> {
        Ok(self
            .db
            .collection::<mongodb::bson::Document>("products")
            .count_documents(doc! { "categoryId": category_id })
            .await?)
    }
}
