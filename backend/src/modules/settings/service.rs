use mongodb::bson::{oid::ObjectId, Bson};
use validator::Validate;

use crate::{
    common::errors::{AppError, AppResult},
    modules::audit::{model::change_doc, service::AuditService},
};

use super::{
    dto::UpdateSettingsRequest,
    model::{StoreSettings, STORE_KEY},
    repository::SettingsRepository,
};

#[derive(Clone)]
pub struct SettingsService {
    settings: SettingsRepository,
    audit: AuditService,
}

impl SettingsService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            settings: SettingsRepository::new(db),
            audit: AuditService::new(db),
        }
    }

    pub fn repository(&self) -> &SettingsRepository {
        &self.settings
    }

    /// The stored settings, or the DATABASE.md section 18 defaults
    /// when no document has been saved yet. Reads never write.
    pub async fn get_settings(&self) -> AppResult<StoreSettings> {
        match self.settings.find_by_key(STORE_KEY).await? {
            Some(doc) => Ok(doc.value),
            None => Ok(StoreSettings::defaults()),
        }
    }

    /// Validate and persist new settings (admin only — enforced by
    /// the route's AdminUser extractor), stamping the acting admin
    /// and recording a `settings.updated` audit entry.
    pub async fn update_settings(
        &self,
        admin_id: ObjectId,
        input: UpdateSettingsRequest,
    ) -> AppResult<StoreSettings> {
        input
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))?;
        let previous = self.get_settings().await?;
        let settings = input.into_settings();
        self.settings.upsert(&settings, admin_id).await?;
        self.audit
            .record(
                admin_id,
                "settings.updated",
                "settings",
                STORE_KEY.to_string(),
                change_doc(&[
                    (
                        "storeName",
                        Bson::String(previous.store_name.clone()),
                        Bson::String(settings.store_name.clone()),
                    ),
                    (
                        "defaultShippingCost",
                        Bson::Int64(previous.shipping.default_shipping_cost),
                        Bson::Int64(settings.shipping.default_shipping_cost),
                    ),
                    (
                        "freeShippingThreshold",
                        Bson::Int64(previous.shipping.free_shipping_threshold),
                        Bson::Int64(settings.shipping.free_shipping_threshold),
                    ),
                    (
                        "taxEnabled",
                        Bson::Boolean(previous.tax.enabled),
                        Bson::Boolean(settings.tax.enabled),
                    ),
                    (
                        "taxRate",
                        Bson::Double(previous.tax.rate),
                        Bson::Double(settings.tax.rate),
                    ),
                ]),
            )
            .await;
        Ok(settings)
    }
}
