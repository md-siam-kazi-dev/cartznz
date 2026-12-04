use futures_util::TryStreamExt;
use mongodb::bson::{doc, oid::ObjectId, Bson, DateTime};

use crate::{
    common::{
        errors::{AppError, AppResult},
        responses::PaginatedData,
    },
    modules::{
        audit::{model::change_doc, service::AuditService},
        products::{
            model::STATUS_ARCHIVED,
            repository::ProductRepository,
            validate::{apply_adjustment, compute_in_stock},
        },
    },
};

use super::{
    dto::{
        AdjustInventoryRequest, AdjustInventoryResponse, InventoryListQuery,
        InventoryMovementResponse, LowStockEntry, MovementsQuery,
    },
    model::{InventoryMovement, MOVEMENT_ADJUSTMENT},
    repository::InventoryRepository,
};

#[derive(Clone)]
pub struct InventoryService {
    products: ProductRepository,
    inventory: InventoryRepository,
    audit: AuditService,
    db: mongodb::Database,
}

impl InventoryService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            products: ProductRepository::new(db),
            inventory: InventoryRepository::new(db),
            audit: AuditService::new(db),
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

        self.audit
            .record(
                admin_id,
                "inventory.adjusted",
                "product",
                product_id.to_hex(),
                change_doc(&[(
                    "quantity",
                    Bson::Int64(previous),
                    Bson::Int64(new_quantity),
                )]),
            )
            .await;

        Ok(AdjustInventoryResponse {
            movement: InventoryMovementResponse::from(&stored),
            product_id: product_id.to_hex(),
            variant_id: variant_id.map(|id| id.to_hex()),
            previous_quantity: previous,
            new_quantity,
        })
    }

    /// Every tracked stock row (one per product, or per variant for
    /// variant products) across the non-archived catalog. Computed in
    /// Rust: at MVP catalog sizes this is simpler and safer than the
    /// equivalent `$expr` aggregation, and these are occasional admin
    /// views.
    async fn stock_rows(&self) -> AppResult<Vec<LowStockEntry>> {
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
                    entries.push(LowStockEntry {
                        product_id: product_id.clone(),
                        product_name: product.name.clone(),
                        product_slug: product.slug.clone(),
                        sku: variant.sku.clone(),
                        variant_id: Some(variant.id.to_hex()),
                        variant_name: Some(variant.name.clone()),
                        quantity: inv.quantity,
                        reserved: inv.reserved,
                        available: inv.quantity - inv.reserved,
                        low_stock_threshold: inv.low_stock_threshold,
                    });
                }
            } else {
                let inv = &product.inventory;
                if inv.track_inventory {
                    entries.push(LowStockEntry {
                        product_id: product_id.clone(),
                        product_name: product.name.clone(),
                        product_slug: product.slug.clone(),
                        sku: product.sku.clone(),
                        variant_id: None,
                        variant_name: None,
                        quantity: inv.quantity,
                        reserved: inv.reserved,
                        available: inv.quantity - inv.reserved,
                        low_stock_threshold: inv.low_stock_threshold,
                    });
                }
            }
        }
        Ok(entries)
    }

    /// Products and variants at or below their low-stock threshold.
    pub async fn low_stock(&self) -> AppResult<Vec<LowStockEntry>> {
        Ok(self
            .stock_rows()
            .await?
            .into_iter()
            .filter(|row| row.available <= row.low_stock_threshold)
            .collect())
    }

    /// The full admin inventory table (Phase 5), with optional text
    /// search (product name / SKU) and a low-stock-only filter.
    pub async fn list_stock(
        &self,
        query: &InventoryListQuery,
    ) -> AppResult<Vec<LowStockEntry>> {
        let mut rows = self.stock_rows().await?;
        if query.low_stock_only {
            rows.retain(|row| row.available <= row.low_stock_threshold);
        }
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let needle = q.to_lowercase();
            rows.retain(|row| {
                row.product_name.to_lowercase().contains(&needle)
                    || row.sku.to_lowercase().contains(&needle)
            });
        }
        Ok(rows)
    }

    /// Movement history for the admin inventory page (Phase 5).
    pub async fn movements(
        &self,
        query: &MovementsQuery,
    ) -> AppResult<PaginatedData<InventoryMovementResponse>> {
        let product_id = match &query.product_id {
            Some(raw) => Some(Self::parse_id(raw, "productId")?),
            None => None,
        };
        let pagination = query.pagination();
        let (movements, total) = self
            .inventory
            .list_movements(product_id, pagination.skip(), pagination.limit())
            .await?;
        Ok(PaginatedData {
            items: movements
                .iter()
                .map(InventoryMovementResponse::from)
                .collect(),
            pagination: pagination.meta(total),
        })
    }
}
