use mongodb::{
    bson::{doc, oid::ObjectId, Document},
    Collection,
};

use crate::common::errors::AppResult;

use super::model::InventoryMovement;

#[derive(Clone)]
pub struct InventoryRepository {
    movements: Collection<InventoryMovement>,
}

impl InventoryRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            movements: db.collection::<InventoryMovement>("inventory_movements"),
        }
    }

    pub async fn insert_movement(&self, movement: &InventoryMovement) -> AppResult<ObjectId> {
        let result = self.movements.insert_one(movement).await?;
        result
            .inserted_id
            .as_object_id()
            .ok_or_else(|| crate::common::errors::AppError::Internal("missing inserted id".into()))
    }

    /// Movement history (Phase 5 admin inventory page), newest first,
    /// optionally restricted to one product.
    pub async fn list_movements(
        &self,
        product_id: Option<ObjectId>,
        skip: u64,
        limit: u64,
    ) -> AppResult<(Vec<InventoryMovement>, u64)> {
        use futures_util::TryStreamExt;
        use mongodb::options::FindOptions;
        let filter: Document = match product_id {
            Some(id) => doc! { "productId": id },
            None => doc! {},
        };
        let total = self.movements.count_documents(filter.clone()).await?;
        let options = FindOptions::builder()
            .sort(doc! { "createdAt": -1 })
            .skip(skip)
            .limit(limit as i64)
            .build();
        let cursor = self.movements.find(filter).with_options(options).await?;
        let items: Vec<InventoryMovement> = cursor.try_collect().await?;
        Ok((items, total))
    }
}
