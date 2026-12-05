use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    options::UpdateOptions,
    Collection,
};

use crate::common::errors::{AppError, AppResult};

use super::model::{SettingsDoc, StoreSettings, STORE_KEY};

#[derive(Clone)]
pub struct SettingsRepository {
    settings: Collection<SettingsDoc>,
}

impl SettingsRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            settings: db.collection::<SettingsDoc>("settings"),
        }
    }

    pub async fn find_by_key(&self, key: &str) -> AppResult<Option<SettingsDoc>> {
        Ok(self.settings.find_one(doc! { "key": key }).await?)
    }

    /// Insert or replace the `store` document's value, stamping the
    /// admin who made the change and the write time. `key` and
    /// `createdAt` are set only on the first write ($setOnInsert).
    pub async fn upsert(
        &self,
        value: &StoreSettings,
        updated_by: ObjectId,
    ) -> AppResult<()> {
        let now = DateTime::now();
        let value_bson = mongodb::bson::to_bson(value).map_err(|e| {
            AppError::Internal(format!("settings serialization failed: {e}"))
        })?;
        let options = UpdateOptions::builder().upsert(true).build();
        self.settings
            .update_one(
                doc! { "key": STORE_KEY },
                doc! {
                    "$set": {
                        "value": value_bson,
                        "updatedBy": updated_by,
                        "updatedAt": now,
                    },
                    "$setOnInsert": {
                        "key": STORE_KEY,
                        "createdAt": now,
                    },
                },
            )
            .with_options(options)
            .await?;
        Ok(())
    }
}
