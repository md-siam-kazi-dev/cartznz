use futures_util::TryStreamExt;
use mongodb::bson::{doc, oid::ObjectId, DateTime};

use crate::{
    common::errors::{AppError, AppResult},
    modules::products::{
        model::STATUS_ARCHIVED,
        repository::ProductRepository,
        validate::{apply_adjustment, compute_in_stock},
    },
};

use super::{
    dto::{AdjustInventoryRequest, AdjustInventoryResponse, InventoryMovementResponse, LowStockEntry},
    model::{InventoryMovement, MOVEMENT_ADJUSTMENT},
    repository::InventoryRepository,
};

#[derive(Clone)]
pub struct InventoryService {
    products: ProductRepository,
    inventory: InventoryRepository,
    db: mongodb::Database,
}

impl InventoryService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            products: ProductRepository::new(db),
            inventory: InventoryRepository::new(db),
            db: db.clone(),
        }
    }

    fn parse_id(raw: &str, field: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::Validation(format!("{field} is not a valid id")))
    }

    /// Adjust stock for a product or one of its variants and record the
    /// movement. Rejects anything that would drive stock negative
    /// (enforced by `validate::apply_adjustment`).
    pub async fn adjust(
        &self,
        product_id_raw: &str,
        admin_id: ObjectId,
        input: AdjustInventoryRequest,
    ) -> AppResult<AdjustInventoryResponse> {
        if input.reason.trim().is_empty() {
            return Err(AppError::Validation(
                "a reason is required for every inventory adjustment".into(),
            ));
        }
        let product_id = Self::parse_id(product_id_raw, "id")?;
        let mut product = self
            .products
            .find_by_id(product_id)
            .await?
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))?;

        let variant_id = match &input.variant_id {
            Some(raw) => Some(Self::parse_id(raw, "variant_id")?),
            None => None,
        };

        let (previous, new_quantity) = if let Some(vid) = variant_id {
            let variant = product
                .variants
                .iter_mut()
                .find(|v| v.id == vid)
                .ok_or_else(|| AppError::Validation("variant not found on this product".into()))?;
            let previous = variant.inventory.quantity;
            let next = apply_adjustment(
                previous,
                variant.inventory.reserved,
                input.delta,
                input.new_quantity,
            )?;
            variant.inventory.quantity = next;
            (previous, next)
        } else {
            if product.has_variants {
                return Err(AppError::Validation(
                    "variant_id is required: this product tracks stock per variant".into(),
                ));
            }
            let previous = product.inventory.quantity;
            let next = apply_adjustment(
                previous,
                product.inventory.reserved,
                input.delta,
                input.new_quantity,
            )?;
            product.inventory.quantity = next;
            (previous, next)
        };

        product.in_stock = compute_in_stock(&product);
        product.updated_at = DateTime::now();
        self.products.replace(&product).await?;

        let movement = InventoryMovement {
            id: None,
            product_id,
            variant_id,
            movement_type: MOVEMENT_ADJUSTMENT.to_string(),
            quantity: new_quantity - previous,
            previous_quantity: previous,
            new_quantity,
            reason: input.reason.trim().to_string(),
            created_by: admin_id,
            created_at: DateTime::now(),
        };
        let movement_id = self.inventory.insert_movement(&movement).await?;
        let mut stored = movement;
        stored.id = Some(movement_id);

        Ok(AdjustInventoryResponse {
            movement: InventoryMovementResponse::from(&stored),
            product_id: product_id.to_hex(),
            variant_id: variant_id.map(|id| id.to_hex()),
            previous_quantity: previous,
            new_quantity,
        })
    }

    /// Products and variants at or below their low-stock threshold.
    /// Filtered in Rust from the non-archived catalog: at MVP catalog
    /// sizes this is simpler and safer than the equivalent `$expr`
    /// aggregation, and the report is an occasional admin view.
    pub async fn low_stock(&self) -> AppResult<Vec<LowStockEntry>> {
        let collection = self
            .db
            .collection::<crate::modules::products::model::Product>("products");
        let cursor = collection
            .find(doc! { "status": { "$ne": STATUS_ARCHIVED } })
            .await?;
        let products: Vec<crate::modules::products::model::Product> =
            cursor.try_collect().await?;

        let mut entries = Vec::new();
        for product in &products {
            let product_id = product.id.map(|id| id.to_hex()).unwrap_or_default();
            if product.has_variants {
                for variant in &product.variants {
                    let inv = &variant.inventory;
                    if !inv.track_inventory {
                        continue;
                    }
                    let available = inv.quantity - inv.reserved;
                    if available <= inv.low_stock_threshold {
                        entries.push(LowStockEntry {
                            product_id: product_id.clone(),
                            product_name: product.name.clone(),
                            product_slug: product.slug.clone(),
                            sku: variant.sku.clone(),
                            variant_id: Some(variant.id.to_hex()),
                            variant_name: Some(variant.name.clone()),
                            quantity: inv.quantity,
                            reserved: inv.reserved,
                            available,
                            low_stock_threshold: inv.low_stock_threshold,
                        });
                    }
                }
            } else {
                let inv = &product.inventory;
                if inv.track_inventory {
                    let available = inv.quantity - inv.reserved;
                    if available <= inv.low_stock_threshold {
                        entries.push(LowStockEntry {
                            product_id: product_id.clone(),
                            product_name: product.name.clone(),
                            product_slug: product.slug.clone(),
                            sku: product.sku.clone(),
                            variant_id: None,
                            variant_name: None,
                            quantity: inv.quantity,
                            reserved: inv.reserved,
                            available,
                            low_stock_threshold: inv.low_stock_threshold,
                        });
                    }
                }
            }
        }
        Ok(entries)
    }
}
