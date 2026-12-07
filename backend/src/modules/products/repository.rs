use futures_util::TryStreamExt;
use mongodb::{
    bson::{doc, oid::ObjectId, Document},
    options::FindOptions,
    Collection,
};

use crate::common::errors::AppResult;

use super::model::Product;

#[derive(Clone)]
pub struct ProductRepository {
    collection: Collection<Product>,
}

impl ProductRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<Product>("products"),
        }
    }

    pub fn collection(&self) -> &Collection<Product> {
        &self.collection
    }

    pub async fn find_by_id(&self, id: ObjectId) -> AppResult<Option<Product>> {
        Ok(self.collection.find_one(doc! { "_id": id }).await?)
    }

    /// The product imported from a given CJ Dropshipping product id,
    /// if any (CJ integration).
    pub async fn find_by_cj_product_id(
        &self,
        cj_product_id: &str,
    ) -> AppResult<Option<Product>> {
        Ok(self
            .collection
            .find_one(doc! { "cjProductId": cj_product_id })
            .await?)
    }

    /// Every product imported from CJ (drives the batched sync).
    pub async fn list_cj_products(&self) -> AppResult<Vec<Product>> {
        let cursor = self
            .collection
            .find(doc! { "cjProductId": { "$type": "string" } })
            .await?;
        Ok(cursor.try_collect().await?)
    }

    pub async fn find_by_slug(&self, slug: &str, active_only: bool) -> AppResult<Option<Product>> {
        let mut filter = doc! { "slug": slug };
        if active_only {
            filter.insert("status", super::model::STATUS_ACTIVE);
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

    /// Is `sku` used as a product SKU by another product?
    pub async fn product_sku_exists(
        &self,
        sku: &str,
        exclude: Option<ObjectId>,
    ) -> AppResult<bool> {
        let mut filter = doc! { "sku": sku };
        if let Some(id) = exclude {
            filter.insert("_id", doc! { "$ne": id });
        }
        Ok(self.collection.count_documents(filter).await? > 0)
    }

    /// Is `sku` used as a variant SKU by another product?
    /// NOTE: variant SKU uniqueness is enforced here in the service
    /// layer — a MongoDB multikey unique index on `variants.sku` cannot
    /// guarantee uniqueness across documents reliably, and cannot see
    /// duplicates inside a single document at all (DATABASE.md §22.3).
    pub async fn variant_sku_exists(
        &self,
        sku: &str,
        exclude: Option<ObjectId>,
    ) -> AppResult<bool> {
        let mut filter = doc! { "variants.sku": sku };
        if let Some(id) = exclude {
            filter.insert("_id", doc! { "$ne": id });
        }
        Ok(self.collection.count_documents(filter).await? > 0)
    }

    pub async fn list(
        &self,
        filter: Document,
        sort: Document,
        skip: u64,
        limit: u64,
    ) -> AppResult<(Vec<Product>, u64)> {
        let total = self.collection.count_documents(filter.clone()).await?;
        let options = FindOptions::builder()
            .sort(sort)
            .skip(skip)
            .limit(limit as i64)
            .build();
        let cursor = self.collection.find(filter).with_options(options).await?;
        let items: Vec<Product> = cursor.try_collect().await?;
        Ok((items, total))
    }

    /// Every product in the catalog (Phase 6 analytics aggregations
    /// run in Rust over fetched documents, like the Phase 5 overview).
    pub async fn list_all(&self) -> AppResult<Vec<Product>> {
        let cursor = self.collection.find(doc! {}).await?;
        Ok(cursor.try_collect().await?)
    }

    pub async fn insert(&self, product: &Product) -> AppResult<ObjectId> {
        let result = self.collection.insert_one(product).await?;
        result
            .inserted_id
            .as_object_id()
            .ok_or_else(|| crate::common::errors::AppError::Internal("missing inserted id".into()))
    }

    pub async fn replace(&self, product: &Product) -> AppResult<()> {
        let id = product
            .id
            .ok_or_else(|| crate::common::errors::AppError::Internal("product has no id".into()))?;
        self.collection.replace_one(doc! { "_id": id }, product).await?;
        Ok(())
    }

    pub async fn count_all(&self) -> AppResult<u64> {
        Ok(self.collection.count_documents(doc! {}).await?)
    }

    pub async fn count_by_status(&self, status: &str) -> AppResult<u64> {
        Ok(self
            .collection
            .count_documents(doc! { "status": status })
            .await?)
    }

    /// How many products are currently flagged featured — the
    /// homepage section is capped (see MAX_FEATURED_PRODUCTS).
    pub async fn count_featured(&self) -> AppResult<u64> {
        Ok(self
            .collection
            .count_documents(doc! { "isFeatured": true })
            .await?)
    }

    /// Store the denormalized rating summary maintained by the
    /// reviews module (Phase 5).
    pub async fn update_rating(
        &self,
        id: ObjectId,
        average: f64,
        count: i64,
    ) -> AppResult<()> {
        self.collection
            .update_one(
                doc! { "_id": id },
                doc! {
                    "$set": {
                        "rating.average": average,
                        "rating.count": count,
                        "updatedAt": mongodb::bson::DateTime::now(),
                    }
                },
            )
            .await?;
        Ok(())
    }
}
