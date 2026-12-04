use std::sync::Arc;

use mongodb::bson::DateTime;
use serde_json::Value;

use crate::{
    common::errors::{AppError, AppResult},
    config::AppConfig,
    infrastructure::payment::{verify_signature, PaymentGateway},
    modules::{
        cart::service::CheckoutLine,
        coupons::repository::CouponRepository,
        orders::{
            model::{
                Order, StatusHistoryEntry, ORDER_CANCELLED, PAYMENT_FAILED, PAYMENT_PAID,
            },
            repository::OrderRepository,
            reservation::ReservationService,
        },
    },
};

use super::{
    model::{Payment, STATUS_FAILED, STATUS_PAID, STATUS_PENDING},
    repository::PaymentRepository,
};

#[derive(Clone)]
pub struct PaymentService {
    payments: PaymentRepository,
    orders: OrderRepository,
    coupons: CouponRepository,
    reservations: ReservationService,
    config: Arc<AppConfig>,
    db: mongodb::Database,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct WebhookOutcome {
    pub received: bool,
    pub duplicate: bool,
    pub handled: bool,
    pub event_type: String,
}

impl PaymentService {
    pub fn new(db: &mongodb::Database, config: Arc<AppConfig>) -> Self {
        Self {
            payments: PaymentRepository::new(db),
            orders: OrderRepository::new(db),
            coupons: CouponRepository::new(db),
            reservations: ReservationService::new(db),
            config,
            db: db.clone(),
        }
    }

    pub fn repository(&self) -> &PaymentRepository {
        &self.payments
    }

    pub fn gateway(&self) -> PaymentGateway {
        PaymentGateway::from_config(&self.config)
    }

    pub async fn create_payment_record(
        &self,
        order: &Order,
    ) -> AppResult<Payment> {
        let now = DateTime::now();
        let payment = Payment {
            id: None,
            order_id: order.id.unwrap_or_default(),
            user_id: order.user_id,
            payment_method: "stripe_card".to_string(),
            provider: "stripe".to_string(),
            provider_transaction_id: None,
            amount: order.pricing.total,
            refunded_amount: 0,
            refund_ids: Vec::new(),
            currency: "USD".to_string(),
            status: STATUS_PENDING.to_string(),
            paid_at: None,
            created_at: now,
            updated_at: now,
        };
        let id = self.payments.insert(&payment).await?;
        let mut stored = payment;
        stored.id = Some(id);
        Ok(stored)
    }

    // -----------------------------------------------------------------
    // Webhook (POST /payments/webhook/stripe)
    // -----------------------------------------------------------------

    /// Handle one raw Stripe webhook delivery. The signature IS the
    /// authentication; `raw_body` must be the exact request bytes.
    pub async fn handle_webhook(
        &self,
        raw_body: &[u8],
        signature_header: &str,
    ) -> AppResult<WebhookOutcome> {
        let secret = self.config.stripe_webhook_secret.as_deref().ok_or_else(|| {
            AppError::PaymentNotConfigured(
                "set STRIPE_WEBHOOK_SECRET to receive Stripe webhooks".into(),
            )
        })?;
        let now = chrono::Utc::now().timestamp();
        verify_signature(raw_body, signature_header, secret, now).map_err(|reason| {
            tracing::warn!("stripe webhook signature rejected: {reason}");
            AppError::Unauthorized
        })?;

        let event: Value = serde_json::from_slice(raw_body)
            .map_err(|e| AppError::BadRequest(format!("invalid webhook payload: {e}")))?;
        let event_id = event
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let event_type = event
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        // Idempotency: a duplicate delivery returns 200 without
        // re-applying any effects.
        if !event_id.is_empty() && !self.payments.claim_event(&event_id, &event_type).await? {
            return Ok(WebhookOutcome {
                received: true,
                duplicate: true,
                handled: false,
                event_type,
            });
        }

        let handled = match event_type.as_str() {
            "payment_intent.succeeded" => self.on_payment_succeeded(&event).await?,
            "payment_intent.payment_failed" | "payment_intent.canceled" => {
                self.on_payment_failed(&event).await?
            }
            _ => false, // unknown event types are acknowledged and ignored
        };

        Ok(WebhookOutcome {
            received: true,
            duplicate: false,
            handled,
            event_type,
        })
    }

    fn intent_id_of(event: &Value) -> Option<String> {
        event
            .get("data")
            .and_then(|d| d.get("object"))
            .and_then(|o| o.get("id"))
            .and_then(Value::as_str)
            .map(str::to_string)
    }

    async fn load_payment_and_order(
        &self,
        event: &Value,
    ) -> AppResult<Option<(Payment, Order)>> {
        let Some(intent_id) = Self::intent_id_of(event) else {
            return Ok(None);
        };
        let Some(payment) = self.payments.find_by_intent(&intent_id).await? else {
            tracing::warn!("stripe webhook for unknown payment intent {intent_id}");
            return Ok(None);
        };
        let Some(order) = self.orders.find_by_id(payment.order_id).await? else {
            return Ok(None);
        };
        Ok(Some((payment, order)))
    }

    fn lines_of(order: &Order) -> Vec<CheckoutLine> {
        order
            .items
            .iter()
            .map(|item| CheckoutLine {
                product_id: item.product_id,
                variant_id: item.variant_id,
                name: item.name.clone(),
                sku: item.sku.clone(),
                image: item.image.clone(),
                variant_name: item.variant_name.clone(),
                unit_price: item.unit_price,
                quantity: item.quantity,
                track_inventory: item.track_inventory,
            })
            .collect()
    }

    async fn restore_coupon_usage(&self, order: &Order) -> AppResult<()> {
        if let Some(redemption) = self
            .coupons
            .find_redemption_by_order(order.id.unwrap_or_default())
            .await?
        {
            self.coupons.decrement_used(redemption.coupon_id).await?;
            self.coupons
                .delete_redemption_by_order(order.id.unwrap_or_default())
                .await?;
        }
        Ok(())
    }

    async fn on_payment_succeeded(&self, event: &Value) -> AppResult<bool> {
        let Some((payment, mut order)) = self.load_payment_and_order(event).await? else {
            return Ok(false);
        };
        if payment.status == STATUS_PAID || order.payment_status == PAYMENT_PAID {
            return Ok(true); // already applied (e.g. event-id claim raced)
        }
        let payment_id = payment.id.unwrap_or_default();
        self.payments.set_status(payment_id, STATUS_PAID, true).await?;

        let reason = format!("Order {} payment confirmed", order.order_number);
        for line in Self::lines_of(&order) {
            self.reservations
                .convert_to_sale(&line, &reason, order.user_id)
                .await?;
        }

        order.payment_status = PAYMENT_PAID.to_string();
        order.status_history.push(StatusHistoryEntry {
            status: order.order_status.clone(),
            changed_by: None,
            note: "Payment confirmed by Stripe".to_string(),
            created_at: DateTime::now(),
        });
        order.updated_at = DateTime::now();
        self.orders.replace(&order).await?;
        Ok(true)
    }

    async fn on_payment_failed(&self, event: &Value) -> AppResult<bool> {
        let Some((payment, mut order)) = self.load_payment_and_order(event).await? else {
            return Ok(false);
        };
        if payment.status == STATUS_FAILED && order.order_status == ORDER_CANCELLED {
            return Ok(true); // already applied
        }
        let payment_id = payment.id.unwrap_or_default();
        self.payments.set_status(payment_id, STATUS_FAILED, false).await?;

        let reason = format!("Order {} payment failed", order.order_number);
        for line in Self::lines_of(&order) {
            self.reservations
                .release(&line, &reason, order.user_id)
                .await?;
        }
        self.restore_coupon_usage(&order).await?;

        order.payment_status = PAYMENT_FAILED.to_string();
        order.order_status = ORDER_CANCELLED.to_string();
        order.status_history.push(StatusHistoryEntry {
            status: ORDER_CANCELLED.to_string(),
            changed_by: None,
            note: "Order cancelled: payment failed".to_string(),
            created_at: DateTime::now(),
        });
        order.updated_at = DateTime::now();
        self.orders.replace(&order).await?;
        Ok(true)
    }

    pub fn db(&self) -> &mongodb::Database {
        &self.db
    }
}
