use mongodb::{bson::oid::ObjectId, Collection};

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
}
