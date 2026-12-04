//! Inventory reservations for orders (DATABASE.md section 25,
//! ARCHITECTURE.md section 8.4–8.5).
//!
//! A reservation increments `inventory.reserved` (product level, or the
//! variant's bucket for variant products) without touching physical
//! quantity. It is:
//!   * converted on payment success — quantity and reserved both drop
//!     (movement type `sale`),
//!   * released on payment failure / cancellation / expiry — reserved
//!     drops back (movement type `reservation_release`),
//!   * created at order time (movement type `reservation`).
//!
//! Every mutation is a conditional update guarded by the bucket's
//! current `reserved` (and `quantity` for conversion) values —
//! optimistic concurrency: if a concurrent checkout moved the bucket,
//! the update matches nothing and the operation reloads and retries,
//! so two checkouts can never reserve the same last unit. Stock is
//! never read and then unconditionally written.
//!
//! Movement records reuse the Phase 3 `inventory_movements` shape: for
//! reservation/release the previous/new quantities describe the
//! `reserved` bucket; for a sale they describe physical quantity.

use mongodb::bson::{doc, oid::ObjectId, DateTime};

use crate::{
    common::errors::{AppError, AppResult},
    modules::{
        cart::service::CheckoutLine,
        inventory::{model::InventoryMovement, repository::InventoryRepository},
        products::{model::Product, repository::ProductRepository},
    },
};

const MAX_ATTEMPTS: usize = 5;

pub const MOVEMENT_RESERVATION: &str = "reservation";
pub const MOVEMENT_RESERVATION_RELEASE: &str = "reservation_release";
pub const MOVEMENT_SALE: &str = "sale";
pub const MOVEMENT_RETURN: &str = "return";

/// Stock available for a new reservation.
pub fn available(quantity: i64, reserved: i64) -> i64 {
    quantity - reserved
}

/// Pure availability check used by both the service and the tests.
pub fn can_reserve(quantity: i64, reserved: i64, track_inventory: bool, want: i64) -> bool {
    !track_inventory || available(quantity, reserved) >= want
}

#[derive(Clone)]
pub struct ReservationService {
    products: ProductRepository,
    inventory: InventoryRepository,
}

impl ReservationService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            products: ProductRepository::new(db),
            inventory: InventoryRepository::new(db),
        }
    }

    async fn load(&self, product_id: ObjectId) -> AppResult<Product> {
        self.products
            .find_by_id(product_id)
            .await?
            .ok_or_else(|| AppError::NotFound("product not found".to_string()))
    }

    /// (quantity, reserved) of the line's bucket in a loaded product.
    fn bucket(product: &Product, line: &CheckoutLine) -> AppResult<(i64, i64, bool)> {
        if let Some(variant_id) = line.variant_id {
            let variant = product
                .variants
                .iter()
                .find(|v| v.id == variant_id)
                .ok_or_else(|| {
                    AppError::Validation("variant no longer exists on this product".into())
                })?;
            Ok((
                variant.inventory.quantity,
                variant.inventory.reserved,
                variant.inventory.track_inventory,
            ))
        } else {
            Ok((
                product.inventory.quantity,
                product.inventory.reserved,
                product.inventory.track_inventory,
            ))
        }
    }

    /// Conditional bucket update: applies `$inc` to the reserved bucket
    /// (and optionally physical quantity) only when the bucket still
    /// holds the expected values. Returns false when a concurrent write
    /// won the race and the caller should reload + retry.
    async fn conditional_update(
        &self,
        line: &CheckoutLine,
        expected_quantity: i64,
        expected_reserved: i64,
        reserved_delta: i64,
        quantity_delta: i64,
    ) -> AppResult<bool> {
        let mut filter = doc! { "_id": line.product_id };
        let mut update = doc! { "$set": { "updatedAt": DateTime::now() } };
        let mut inc = doc! {};
        if let Some(variant_id) = line.variant_id {
            filter.insert("variants._id", variant_id);
            filter.insert("variants.inventory.reserved", expected_reserved);
            if quantity_delta != 0 {
                filter.insert("variants.inventory.quantity", expected_quantity);
                inc.insert("variants.$.inventory.quantity", quantity_delta);
            }
            inc.insert("variants.$.inventory.reserved", reserved_delta);
        } else {
            filter.insert("inventory.reserved", expected_reserved);
            if quantity_delta != 0 {
                filter.insert("inventory.quantity", expected_quantity);
                inc.insert("inventory.quantity", quantity_delta);
            }
            inc.insert("inventory.reserved", reserved_delta);
        }
        update.insert("$inc", inc);
        let result = self
            .products
            .collection()
            .update_one(filter, update)
            .await?;
        Ok(result.modified_count == 1)
    }

    async fn record_movement(
        &self,
        line: &CheckoutLine,
        movement_type: &str,
        signed_change: i64,
        previous: i64,
        new: i64,
        reason: &str,
        actor: ObjectId,
    ) -> AppResult<()> {
        let movement = InventoryMovement {
            id: None,
            product_id: line.product_id,
            variant_id: line.variant_id,
            movement_type: movement_type.to_string(),
            quantity: signed_change,
            previous_quantity: previous,
            new_quantity: new,
            reason: reason.to_string(),
            created_by: actor,
            created_at: DateTime::now(),
        };
        self.inventory.insert_movement(&movement).await?;
        Ok(())
    }

    /// Reserve stock for one validated checkout line.
    pub async fn reserve(
        &self,
        line: &CheckoutLine,
        reason: &str,
        actor: ObjectId,
    ) -> AppResult<()> {
        if !line.track_inventory {
            return Ok(());
        }
        for _ in 0..MAX_ATTEMPTS {
            let product = self.load(line.product_id).await?;
            let (quantity, reserved, track) = Self::bucket(&product, line)?;
            if !can_reserve(quantity, reserved, track, line.quantity) {
                return Err(AppError::InsufficientStock(format!(
                    "only {} available for {}",
                    available(quantity, reserved).max(0),
                    line.name
                )));
            }
            if self
                .conditional_update(line, quantity, reserved, line.quantity, 0)
                .await?
            {
                self.record_movement(
                    line,
                    MOVEMENT_RESERVATION,
                    line.quantity,
                    reserved,
                    reserved + line.quantity,
                    reason,
                    actor,
                )
                .await?;
                return Ok(());
            }
        }
        Err(AppError::Conflict(
            "stock changed while reserving; please retry checkout".into(),
        ))
    }

    /// Release a reservation (payment failed, order cancelled, intent
    /// creation failed). Idempotent in effect: a bucket that no longer
    /// holds the reservation is left alone.
    pub async fn release(
        &self,
        line: &CheckoutLine,
        reason: &str,
        actor: ObjectId,
    ) -> AppResult<()> {
        if !line.track_inventory {
            return Ok(());
        }
        for _ in 0..MAX_ATTEMPTS {
            let product = self.load(line.product_id).await?;
            let (quantity, reserved, _track) = Self::bucket(&product, line)?;
            let _ = quantity;
            if reserved < line.quantity {
                // Nothing (or less than this line) is reserved — a
                // previous release already ran.
                return Ok(());
            }
            if self
                .conditional_update(line, quantity, reserved, -line.quantity, 0)
                .await?
            {
                self.record_movement(
                    line,
                    MOVEMENT_RESERVATION_RELEASE,
                    -line.quantity,
                    reserved,
                    reserved - line.quantity,
                    reason,
                    actor,
                )
                .await?;
                return Ok(());
            }
        }
        Ok(())
    }

    /// Return a sold line to stock (admin refund with `restock: true`,
    /// Phase 5): physical quantity increases by the line quantity;
    /// the reserved bucket is untouched (the reservation was already
    /// converted to a sale when payment succeeded). Movement type
    /// `return` describes the physical quantity bucket.
    pub async fn restock(
        &self,
        line: &CheckoutLine,
        reason: &str,
        actor: ObjectId,
    ) -> AppResult<()> {
        if !line.track_inventory {
            return Ok(());
        }
        for _ in 0..MAX_ATTEMPTS {
            let product = self.load(line.product_id).await?;
            let (quantity, reserved, _track) = Self::bucket(&product, line)?;
            if self
                .conditional_update(line, quantity, reserved, 0, line.quantity)
                .await?
            {
                self.record_movement(
                    line,
                    MOVEMENT_RETURN,
                    line.quantity,
                    quantity,
                    quantity + line.quantity,
                    reason,
                    actor,
                )
                .await?;
                return Ok(());
            }
        }
        Err(AppError::Conflict(
            "stock changed while restocking; please retry".into(),
        ))
    }

    /// Convert a reservation into a sale when payment succeeds:
    /// physical quantity and reserved both decrease.
    pub async fn convert_to_sale(
        &self,
        line: &CheckoutLine,
        reason: &str,
        actor: ObjectId,
    ) -> AppResult<()> {
        if !line.track_inventory {
            return Ok(());
        }
        for _ in 0..MAX_ATTEMPTS {
            let product = self.load(line.product_id).await?;
            let (quantity, reserved, _track) = Self::bucket(&product, line)?;
            if reserved < line.quantity || quantity < line.quantity {
                // Already converted (duplicate webhook) or stock was
                // adjusted meanwhile — do not drive stock negative.
                return Ok(());
            }
            if self
                .conditional_update(line, quantity, reserved, -line.quantity, -line.quantity)
                .await?
            {
                self.record_movement(
                    line,
                    MOVEMENT_SALE,
                    -line.quantity,
                    quantity,
                    quantity - line.quantity,
                    reason,
                    actor,
                )
                .await?;
                return Ok(());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn availability_math() {
        assert_eq!(available(10, 3), 7);
        assert_eq!(available(5, 5), 0);
        assert!(can_reserve(10, 3, true, 7));
        assert!(!can_reserve(10, 3, true, 8));
        assert!(can_reserve(0, 0, false, 1_000)); // untracked = unlimited
    }
}
