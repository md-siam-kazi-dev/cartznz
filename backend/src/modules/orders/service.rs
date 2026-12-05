use std::sync::Arc;

use mongodb::bson::{oid::ObjectId, DateTime};
use validator::Validate;

use crate::{
    common::{
        errors::{AppError, AppResult},
        pagination::PaginationParams,
        responses::PaginatedData,
    },
    config::AppConfig,
    modules::{
        addresses::{model::ShippingAddress, service::AddressService},
        cart::service::CartService,
        coupons::{
            model::CouponRedemption, repository::CouponRepository, service::CouponService,
        },
        payments::service::PaymentService,
        settings::{model::STORE_KEY, repository::SettingsRepository},
    },
};

use super::{
    dto::{
        AddressSelection, CreateOrderResponse, OrderResponse, PreviewLineResponse,
        PreviewOrderResponse, TrackingResponse,
    },
    model::{
        can_cancel, format_order_number, Order, OrderCoupon, OrderItem, ShippingInfo,
        StatusHistoryEntry, ORDER_CANCELLED, ORDER_PENDING, PAYMENT_PENDING,
    },
    pricing::{self, Pricing, PricingConfig},
    repository::OrderRepository,
    reservation::ReservationService,
};

/// The Idempotency-Key header is required for order creation (PRD
/// section 10.1): a browser retry or double submit must return the
/// original order instead of creating a duplicate.
pub fn require_idempotency_key(header: Option<&str>) -> AppResult<String> {
    match header.map(str::trim) {
        Some(key) if !key.is_empty() && key.len() <= 128 => Ok(key.to_string()),
        _ => Err(AppError::BadRequest(
            "an Idempotency-Key header is required to create an order".into(),
        )),
    }
}

#[derive(Clone)]
pub struct OrderService {
    orders: OrderRepository,
    carts: CartService,
    addresses: AddressService,
    coupons: CouponService,
    coupon_repo: CouponRepository,
    reservations: ReservationService,
    payments: PaymentService,
    settings: SettingsRepository,
    config: Arc<AppConfig>,
}

impl OrderService {
    pub fn new(db: &mongodb::Database, config: Arc<AppConfig>) -> Self {
        Self {
            orders: OrderRepository::new(db),
            carts: CartService::new(db),
            addresses: AddressService::new(db),
            coupons: CouponService::new(db),
            coupon_repo: CouponRepository::new(db),
            reservations: ReservationService::new(db),
            payments: PaymentService::new(db, config.clone()),
            settings: SettingsRepository::new(db),
            config,
        }
    }

    // -----------------------------------------------------------------
    // Shared helpers
    // -----------------------------------------------------------------

    async fn resolve_address(
        &self,
        user_id: ObjectId,
        selection: &AddressSelection,
    ) -> AppResult<ShippingAddress> {
        match (&selection.address_id, &selection.shipping_address) {
            (Some(id), None) => {
                let address = self.addresses.get_owned(user_id, id).await?;
                Ok(ShippingAddress::from(&address))
            }
            (None, Some(input)) => {
                input
                    .validate()
                    .map_err(|e| AppError::Validation(e.to_string()))?;
                Ok(input.clone().into_shipping_address())
            }
            (Some(_), Some(_)) => Err(AppError::Validation(
                "provide either address_id or shipping_address, not both".into(),
            )),
            (None, None) => Err(AppError::Validation(
                "a shipping address is required: address_id or shipping_address".into(),
            )),
        }
    }

    /// Price the user's current cart: validate lines, resolve the
    /// effective coupon (explicit code wins over the cart's stored
    /// one), and run the pricing service. No writes happen here.
    async fn price_cart(
        &self,
        user_id: ObjectId,
        explicit_coupon: Option<&str>,
    ) -> AppResult<(Vec<super::super::cart::service::CheckoutLine>, Pricing, Option<crate::modules::coupons::model::Coupon>)> {
        let cart = self.carts.load_cart(user_id).await?;
        let lines = self.carts.validate_for_checkout(&cart).await?;
        let subtotal = lines
            .iter()
            .map(|l| l.unit_price * l.quantity)
            .sum::<i64>();
        let code = explicit_coupon
            .map(str::to_string)
            .or_else(|| cart.coupon_code.clone());
        let coupon = match &code {
            Some(code) => Some(
                self.coupons
                    .validate_for_subtotal(code, user_id, subtotal)
                    .await?,
            ),
            None => None,
        };
        let pricing = pricing::price_order(subtotal, coupon.as_ref(), &self.pricing_config().await?)?;
        Ok((lines, pricing, coupon))
    }

    /// Pricing inputs from the store settings document (DATABASE.md
    /// section 18) when one has been saved; otherwise the AppConfig
    /// env values for shipping with tax disabled.
    async fn pricing_config(&self) -> AppResult<PricingConfig> {
        match self.settings.find_by_key(STORE_KEY).await? {
            Some(doc) => Ok(PricingConfig {
                flat_rate_cents: doc.value.shipping.default_shipping_cost,
                free_threshold_cents: doc.value.shipping.free_shipping_threshold,
                tax_enabled: doc.value.tax.enabled,
                tax_rate_percent: doc.value.tax.rate,
            }),
            None => Ok(PricingConfig::from(&*self.config)),
        }
    }

    // -----------------------------------------------------------------
    // Preview
    // -----------------------------------------------------------------

    pub async fn preview(
        &self,
        user_id: ObjectId,
        selection: &AddressSelection,
        explicit_coupon: Option<&str>,
    ) -> AppResult<PreviewOrderResponse> {
        let address = self.resolve_address(user_id, selection).await?;
        let (lines, pricing, coupon) = self.price_cart(user_id, explicit_coupon).await?;
        Ok(PreviewOrderResponse {
            items: lines
                .iter()
                .map(|l| PreviewLineResponse {
                    product_id: l.product_id.to_hex(),
                    variant_id: l.variant_id.map(|id| id.to_hex()),
                    name: l.name.clone(),
                    sku: l.sku.clone(),
                    image: l.image.clone(),
                    variant_name: l.variant_name.clone(),
                    unit_price: l.unit_price,
                    quantity: l.quantity,
                    line_total: l.unit_price * l.quantity,
                })
                .collect(),
            pricing,
            shipping_address: address,
            coupon_code: coupon.map(|c| c.code),
        })
    }

    // -----------------------------------------------------------------
    // Create
    // -----------------------------------------------------------------

    pub async fn create_order(
        &self,
        user_id: ObjectId,
        selection: &AddressSelection,
        customer_note: Option<String>,
        idempotency_key: &str,
    ) -> AppResult<(CreateOrderResponse, bool)> {
        // A retry with the same key returns the original order.
        if let Some(existing) = self
            .orders
            .find_by_idempotency(user_id, idempotency_key)
            .await?
        {
            let payment = self
                .payments
                .repository()
                .find_by_order(existing.id.unwrap_or_default())
                .await?;
            let client_secret = match &payment {
                Some(payment) => match &payment.provider_transaction_id {
                    Some(intent_id) if self.payments.gateway().is_configured() => self
                        .payments
                        .gateway()
                        .retrieve_payment_intent(intent_id)
                        .await
                        .ok()
                        .and_then(|i| i.client_secret),
                    _ => None,
                },
                None => None,
            };
            return Ok((
                CreateOrderResponse {
                    order: OrderResponse::from(&existing),
                    payment_id: payment
                        .and_then(|p| p.id)
                        .map(|id| id.to_hex())
                        .unwrap_or_default(),
                    client_secret,
                },
                false,
            ));
        }

        // Payments must be configured BEFORE anything is written: a
        // checkout that cannot be paid for must not create orders,
        // reservations, or coupon redemptions.
        let gateway = self.payments.gateway();
        if !gateway.is_configured() {
            return Err(AppError::PaymentNotConfigured(
                "set STRIPE_SECRET_KEY to enable checkout".into(),
            ));
        }

        let address = self.resolve_address(user_id, selection).await?;
        let (lines, pricing, coupon) = self.price_cart(user_id, None).await?;

        // Reserve inventory line by line; on any failure, release
        // everything reserved so far in this request.
        let reason = "Order checkout reservation".to_string();
        let mut reserved: Vec<&crate::modules::cart::service::CheckoutLine> = Vec::new();
        for line in &lines {
            match self.reservations.reserve(line, &reason, user_id).await {
                Ok(()) => reserved.push(line),
                Err(err) => {
                    for done in &reserved {
                        let _ = self
                            .reservations
                            .release(done, "Checkout failed; reservation released", user_id)
                            .await;
                    }
                    return Err(err);
                }
            }
        }

        // Everything below compensates on failure: release the
        // reservations and restore coupon usage.
        let result = self
            .create_order_inner(
                user_id,
                &address,
                customer_note,
                idempotency_key,
                &lines,
                &pricing,
                coupon.as_ref(),
                &gateway,
            )
            .await;
        if result.is_err() {
            for line in &lines {
                let _ = self
                    .reservations
                    .release(line, "Checkout failed; reservation released", user_id)
                    .await;
            }
        }
        result
    }

    #[allow(clippy::too_many_arguments)]
    async fn create_order_inner(
        &self,
        user_id: ObjectId,
        address: &ShippingAddress,
        customer_note: Option<String>,
        idempotency_key: &str,
        lines: &[crate::modules::cart::service::CheckoutLine],
        pricing: &Pricing,
        coupon: Option<&crate::modules::coupons::model::Coupon>,
        gateway: &crate::infrastructure::payment::PaymentGateway,
    ) -> AppResult<(CreateOrderResponse, bool)> {
        // Order number from the atomic daily counter.
        let today = chrono::Utc::now().date_naive();
        let counter_key = format!("order-{}", today.format("%Y%m%d"));
        let sequence = self.orders.next_sequence(&counter_key).await?;
        let order_number = format_order_number(today, sequence);

        let now = DateTime::now();
        let mut order = Order {
            id: None,
            order_number: order_number.clone(),
            user_id,
            items: lines
                .iter()
                .map(|l| OrderItem {
                    product_id: l.product_id,
                    variant_id: l.variant_id,
                    name: l.name.clone(),
                    sku: l.sku.clone(),
                    image: l.image.clone(),
                    variant_name: l.variant_name.clone(),
                    unit_price: l.unit_price,
                    quantity: l.quantity,
                    line_total: l.unit_price * l.quantity,
                    track_inventory: l.track_inventory,
                })
                .collect(),
            pricing: pricing.clone(),
            coupon: coupon.map(|c| OrderCoupon {
                code: c.code.clone(),
                discount_amount: pricing.discount,
            }),
            shipping_address: address.clone(),
            payment_method: "stripe_card".to_string(),
            payment_status: PAYMENT_PENDING.to_string(),
            order_status: ORDER_PENDING.to_string(),
            shipping: ShippingInfo::default(),
            customer_note: customer_note.filter(|n| !n.trim().is_empty()),
            admin_note: None,
            idempotency_key: idempotency_key.to_string(),
            status_history: vec![StatusHistoryEntry {
                status: ORDER_PENDING.to_string(),
                changed_by: Some(user_id),
                note: "Order created".to_string(),
                created_at: now,
            }],
            created_at: now,
            updated_at: now,
        };
        let order_id = self.orders.insert(&order).await?;
        order.id = Some(order_id);

        // Coupon usage: claim one use atomically, then record the
        // redemption. On failure the caller releases reservations; the
        // half-written order is removed here.
        if let Some(coupon) = coupon {
            let coupon_id = coupon.id.unwrap_or_default();
            let claimed = self.coupon_repo.try_increment_used(coupon_id).await?;
            if !claimed {
                let _ = self.orders.delete(order_id).await;
                return Err(AppError::Validation(
                    "this coupon has reached its usage limit".into(),
                ));
            }
            let redemption = CouponRedemption {
                id: None,
                coupon_id,
                user_id,
                order_id,
                discount_amount: pricing.discount,
                created_at: DateTime::now(),
            };
            if let Err(err) = self.coupon_repo.insert_redemption(&redemption).await {
                let _ = self.coupon_repo.decrement_used(coupon_id).await;
                let _ = self.orders.delete(order_id).await;
                return Err(err);
            }
        }

        // Payment record, then the Stripe PaymentIntent.
        let payment = match self.payments.create_payment_record(&order).await {
            Ok(payment) => payment,
            Err(err) => {
                self.compensate_coupon(order_id, coupon).await;
                let _ = self.orders.delete(order_id).await;
                return Err(err);
            }
        };
        let payment_id = payment.id.unwrap_or_default();

        let intent = gateway
            .create_payment_intent(pricing.total, "usd", &order_id.to_hex(), &order_number)
            .await;
        let intent = match intent {
            Ok(intent) => intent,
            Err(err) => {
                // No orphan pending orders: cancel the order, mark the
                // payment failed; the caller releases reservations and
                // this function restores the coupon.
                let mut cancelled = order.clone();
                cancelled.order_status = ORDER_CANCELLED.to_string();
                cancelled.payment_status = crate::modules::orders::model::PAYMENT_FAILED.to_string();
                cancelled.status_history.push(StatusHistoryEntry {
                    status: ORDER_CANCELLED.to_string(),
                    changed_by: None,
                    note: "Order cancelled: payment could not be initiated".to_string(),
                    created_at: DateTime::now(),
                });
                cancelled.updated_at = DateTime::now();
                let _ = self.orders.replace(&cancelled).await;
                let _ = self
                    .payments
                    .repository()
                    .set_status(payment_id, crate::modules::payments::model::STATUS_FAILED, false)
                    .await;
                self.compensate_coupon(order_id, coupon).await;
                return Err(err);
            }
        };
        self.payments
            .repository()
            .set_intent(payment_id, &intent.id)
            .await?;

        // Only now — order, payment and intent all exist — clear the cart.
        self.carts.clear_after_checkout(user_id).await?;

        Ok((
            CreateOrderResponse {
                order: OrderResponse::from(&order),
                payment_id: payment_id.to_hex(),
                client_secret: intent.client_secret,
            },
            true,
        ))
    }

    async fn compensate_coupon(
        &self,
        order_id: ObjectId,
        coupon: Option<&crate::modules::coupons::model::Coupon>,
    ) {
        if let Some(coupon) = coupon {
            let _ = self
                .coupon_repo
                .decrement_used(coupon.id.unwrap_or_default())
                .await;
        }
        let _ = self.coupon_repo.delete_redemption_by_order(order_id).await;
    }

    // -----------------------------------------------------------------
    // Reads + cancellation
    // -----------------------------------------------------------------

    pub async fn list_mine(
        &self,
        user_id: ObjectId,
        pagination: &PaginationParams,
    ) -> AppResult<PaginatedData<OrderResponse>> {
        let (orders, total) = self
            .orders
            .list_for_user(user_id, pagination.skip(), pagination.limit())
            .await?;
        Ok(PaginatedData {
            items: orders.iter().map(OrderResponse::from).collect(),
            pagination: pagination.meta(total),
        })
    }

    pub async fn get_mine(&self, user_id: ObjectId, raw_id: &str) -> AppResult<Order> {
        let id = ObjectId::parse_str(raw_id)
            .map_err(|_| AppError::NotFound("order not found".to_string()))?;
        let order = self
            .orders
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("order not found".to_string()))?;
        if order.user_id != user_id {
            // Orders expose existence across users per the Phase 4 spec
            // (403), unlike addresses which hide behind 404.
            return Err(AppError::Forbidden);
        }
        Ok(order)
    }

    pub async fn tracking(&self, user_id: ObjectId, raw_id: &str) -> AppResult<TrackingResponse> {
        let order = self.get_mine(user_id, raw_id).await?;
        Ok(TrackingResponse {
            order_id: order.id.map(|i| i.to_hex()).unwrap_or_default(),
            order_number: order.order_number.clone(),
            order_status: order.order_status.clone(),
            payment_status: order.payment_status.clone(),
            timeline: order
                .status_history
                .iter()
                .map(super::dto::StatusHistoryResponse::from)
                .collect(),
        })
    }

    pub async fn cancel(&self, user_id: ObjectId, raw_id: &str) -> AppResult<OrderResponse> {
        let mut order = self.get_mine(user_id, raw_id).await?;
        if !can_cancel(&order.order_status, &order.payment_status) {
            if order.payment_status == crate::modules::orders::model::PAYMENT_PAID {
                return Err(AppError::Conflict(
                    "this order is already paid; paid orders are cancelled and refunded through the admin refund flow".into(),
                ));
            }
            return Err(AppError::Conflict(format!(
                "an order in status {} cannot be cancelled",
                order.order_status
            )));
        }

        // Release reservations and restore coupon usage.
        for item in &order.items {
            let line = crate::modules::cart::service::CheckoutLine {
                product_id: item.product_id,
                variant_id: item.variant_id,
                name: item.name.clone(),
                sku: item.sku.clone(),
                image: item.image.clone(),
                variant_name: item.variant_name.clone(),
                unit_price: item.unit_price,
                quantity: item.quantity,
                track_inventory: item.track_inventory,
            };
            self.reservations
                .release(&line, "Order cancelled by customer", user_id)
                .await?;
        }
        if let Some(redemption) = self
            .coupon_repo
            .find_redemption_by_order(order.id.unwrap_or_default())
            .await?
        {
            self.coupon_repo.decrement_used(redemption.coupon_id).await?;
            self.coupon_repo
                .delete_redemption_by_order(order.id.unwrap_or_default())
                .await?;
        }

        order.order_status = ORDER_CANCELLED.to_string();
        order.status_history.push(StatusHistoryEntry {
            status: ORDER_CANCELLED.to_string(),
            changed_by: Some(user_id),
            note: "Order cancelled by customer".to_string(),
            created_at: DateTime::now(),
        });
        order.updated_at = DateTime::now();
        self.orders.replace(&order).await?;
        Ok(OrderResponse::from(&order))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idempotency_key_is_required() {
        assert!(require_idempotency_key(None).is_err());
        assert!(require_idempotency_key(Some("")).is_err());
        assert!(require_idempotency_key(Some("   ")).is_err());
        let err = require_idempotency_key(None).unwrap_err();
        assert_eq!(err.status(), axum::http::StatusCode::BAD_REQUEST);
        assert_eq!(err.code(), "BAD_REQUEST");
    }

    #[test]
    fn idempotency_key_is_trimmed_and_bounded() {
        assert_eq!(
            require_idempotency_key(Some("  checkout-abc-123 ")).unwrap(),
            "checkout-abc-123"
        );
        let too_long = "x".repeat(129);
        assert!(require_idempotency_key(Some(&too_long)).is_err());
    }
}
