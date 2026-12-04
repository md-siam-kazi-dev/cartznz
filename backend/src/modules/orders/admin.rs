//! Admin order management (Phase 5) — PRD section 6.4,
//! ARCHITECTURE.md section 8.1.
//!
//! Status changes go through the `status_machine` transition table.
//! Two money rules are enforced here:
//!   * a PAID order can never be cancelled through the status
//!     endpoint (409 — money must move first, via the refund
//!     endpoint), and
//!   * `refunded` is never a direct status update; it is an outcome
//!     of the refund flow below.
//!
//! Refund semantics (also in the root README):
//!   * refunds are issued against the order's paid Stripe payment;
//!     `amount_cents` omitted means the full remaining amount;
//!   * a partial refund leaves the order status untouched and sets
//!     paymentStatus `partially_refunded`;
//!   * a full refund sets paymentStatus `refunded` and moves the
//!     order to `refunded` when it was delivered/returned, or to
//!     `cancelled` (history note "refunded") when it had not been
//!     delivered yet;
//!   * `restock: true` returns the sold items to stock and is only
//!     accepted on a full refund (a partial refund cannot know which
//!     items came back).

use std::sync::Arc;

use mongodb::bson::{doc, oid::ObjectId, Bson, DateTime, Document};

use crate::{
    common::{
        errors::{AppError, AppResult},
        responses::PaginatedData,
    },
    config::AppConfig,
    modules::{
        audit::{model::change_doc, service::AuditService},
        cart::service::CheckoutLine,
        coupons::repository::CouponRepository,
        payments::{
            model::{Payment, STATUS_PAID, STATUS_PARTIALLY_REFUNDED, STATUS_REFUNDED},
            repository::PaymentRepository,
            service::PaymentService,
        },
        users::{dto::UserResponse, repository::UserRepository},
    },
};

use super::{
    dto::{
        AdminCustomerSummary, AdminOrderDetailResponse, AdminOrderListItem, AdminOrderQuery,
        AdminPaymentResponse, OrderResponse, RefundOrderRequest, RefundOrderResponse,
        UpdateOrderNotesRequest, UpdateOrderStatusRequest,
    },
    model::{
        Order, StatusHistoryEntry, ORDER_CANCELLED, ORDER_DELIVERED, ORDER_REFUNDED,
        ORDER_RETURNED, ORDER_SHIPPED, PAYMENT_PAID, PAYMENT_PARTIALLY_REFUNDED,
    },
    repository::OrderRepository,
    reservation::ReservationService,
    status_machine::{allowed_transitions, can_transition, is_known_status},
};

// ---------------------------------------------------------------------------
// Pure refund math (unit-tested without a DB)
// ---------------------------------------------------------------------------

/// What is still refundable on a payment, in cents.
pub fn refundable_remaining(payment_amount: i64, already_refunded: i64) -> i64 {
    (payment_amount - already_refunded).max(0)
}

/// Whether a payment status can accept a refund at all.
pub fn refund_eligible(payment_status: &str) -> bool {
    payment_status == STATUS_PAID || payment_status == STATUS_PARTIALLY_REFUNDED
}

/// Decide how much a refund call will issue. `requested = None` means
/// the full remaining amount. Errors are client-actionable messages.
pub fn plan_refund(
    payment_amount: i64,
    already_refunded: i64,
    requested: Option<i64>,
    restock: bool,
) -> AppResult<i64> {
    let remaining = refundable_remaining(payment_amount, already_refunded);
    if remaining <= 0 {
        return Err(AppError::Validation(
            "this payment has already been fully refunded".into(),
        ));
    }
    let amount = requested.unwrap_or(remaining);
    if amount <= 0 {
        return Err(AppError::Validation(
            "refund amount must be greater than zero".into(),
        ));
    }
    if amount > remaining {
        return Err(AppError::Validation(format!(
            "refund amount {amount} exceeds the refundable remainder of {remaining} cents"
        )));
    }
    if restock && amount != remaining {
        return Err(AppError::Validation(
            "restock is only available on a full refund of the remaining amount".into(),
        ));
    }
    Ok(amount)
}

/// Order status after a FULL refund (partial refunds never change
/// the order status): delivered/returned orders become `refunded`;
/// anything not yet delivered becomes `cancelled`.
pub fn order_status_after_full_refund(current: &str) -> &'static str {
    match current {
        ORDER_DELIVERED | ORDER_RETURNED => ORDER_REFUNDED,
        _ => ORDER_CANCELLED,
    }
}

// ---------------------------------------------------------------------------
// Service
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub struct AdminOrderService {
    orders: OrderRepository,
    payments: PaymentRepository,
    payment_service: PaymentService,
    users: UserRepository,
    coupons: CouponRepository,
    reservations: ReservationService,
    audit: AuditService,
}

impl AdminOrderService {
    pub fn new(db: &mongodb::Database, config: Arc<AppConfig>) -> Self {
        Self {
            orders: OrderRepository::new(db),
            payments: PaymentRepository::new(db),
            payment_service: PaymentService::new(db, config),
            users: UserRepository::new(db),
            coupons: CouponRepository::new(db),
            reservations: ReservationService::new(db),
            audit: AuditService::new(db),
        }
    }

    fn parse_id(raw: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::NotFound("order not found".to_string()))
    }

    async fn load(&self, raw_id: &str) -> AppResult<Order> {
        let id = Self::parse_id(raw_id)?;
        self.orders
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("order not found".to_string()))
    }

    async fn customer_summary(&self, order: &Order) -> AdminCustomerSummary {
        match self.users.find_by_id(order.user_id).await {
            Ok(Some(user)) => {
                let response = UserResponse::from(&user);
                AdminCustomerSummary {
                    id: response.id,
                    name: response.name,
                    email: response.email,
                    phone: response.phone,
                    created_at: response.created_at,
                }
            }
            // The account may have been removed; fall back to the
            // order's own address snapshot for the name.
            _ => AdminCustomerSummary {
                id: order.user_id.to_hex(),
                name: order.shipping_address.full_name.clone(),
                email: String::new(),
                phone: Some(order.shipping_address.phone.clone()),
                created_at: String::new(),
            },
        }
    }

    fn detail(
        order: &Order,
        customer: AdminCustomerSummary,
        payments: Vec<Payment>,
    ) -> AdminOrderDetailResponse {
        AdminOrderDetailResponse {
            order: OrderResponse::from(order),
            user_id: order.user_id.to_hex(),
            admin_note: order.admin_note.clone(),
            shipping: super::dto::AdminShippingResponse::from(&order.shipping),
            customer,
            payments: payments.iter().map(AdminPaymentResponse::from).collect(),
            allowed_transitions: allowed_transitions(&order.order_status)
                .iter()
                .map(|s| s.to_string())
                .collect(),
        }
    }

    pub async fn get_detail(&self, raw_id: &str) -> AppResult<AdminOrderDetailResponse> {
        let order = self.load(raw_id).await?;
        let customer = self.customer_summary(&order).await;
        let payments = self
            .payments
            .find_all_by_order(order.id.unwrap_or_default())
            .await?;
        Ok(Self::detail(&order, customer, payments))
    }

    // -----------------------------------------------------------------
    // Listing
    // -----------------------------------------------------------------

    pub async fn list(
        &self,
        query: &AdminOrderQuery,
    ) -> AppResult<PaginatedData<AdminOrderListItem>> {
        let mut conditions: Vec<Document> = Vec::new();
        if let Some(status) = &query.order_status {
            if !is_known_status(status) {
                return Err(AppError::Validation(format!(
                    "unknown order status: {status}"
                )));
            }
            conditions.push(doc! { "orderStatus": status });
        }
        if let Some(status) = &query.payment_status {
            conditions.push(doc! { "paymentStatus": status });
        }
        if let Some(range) = date_range(&query.from, &query.to)? {
            conditions.push(doc! { "createdAt": range });
        }
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            let pattern = regex_escape(q);
            let mut or_conditions = vec![
                doc! { "orderNumber": { "$regex": &pattern, "$options": "i" } },
                doc! { "shippingAddress.fullName": { "$regex": &pattern, "$options": "i" } },
                doc! { "shippingAddress.phone": { "$regex": &pattern, "$options": "i" } },
            ];
            // Customer name/email/phone live on the user document;
            // resolve matching users and include their orders.
            let matched_users = self.users.search_ids(&pattern).await?;
            if !matched_users.is_empty() {
                or_conditions.push(doc! { "userId": { "$in": matched_users } });
            }
            conditions.push(doc! { "$or": or_conditions });
        }
        let filter = if conditions.is_empty() {
            doc! {}
        } else {
            doc! { "$and": conditions }
        };

        let pagination = query.pagination();
        let (orders, total) = self
            .orders
            .list_admin(filter, pagination.skip(), pagination.limit())
            .await?;

        // Batch-load the customers for this page.
        let user_ids: Vec<ObjectId> = {
            let mut ids: Vec<ObjectId> = orders.iter().map(|o| o.user_id).collect();
            ids.sort();
            ids.dedup();
            ids
        };
        let users = self.users.find_by_ids(&user_ids).await?;
        let by_id: std::collections::HashMap<ObjectId, _> =
            users.into_iter().filter_map(|u| u.id.map(|id| (id, u))).collect();

        let items = orders
            .iter()
            .map(|order| {
                let user = by_id.get(&order.user_id);
                AdminOrderListItem {
                    order: OrderResponse::from(order),
                    user_id: order.user_id.to_hex(),
                    customer_name: user
                        .map(|u| u.name.clone())
                        .unwrap_or_else(|| order.shipping_address.full_name.clone()),
                    customer_email: user.map(|u| u.email.clone()).unwrap_or_default(),
                }
            })
            .collect();
        Ok(PaginatedData {
            items,
            pagination: pagination.meta(total),
        })
    }

    // -----------------------------------------------------------------
    // Status changes + notes
    // -----------------------------------------------------------------

    pub async fn update_status(
        &self,
        admin_id: ObjectId,
        raw_id: &str,
        input: UpdateOrderStatusRequest,
    ) -> AppResult<AdminOrderDetailResponse> {
        let mut order = self.load(raw_id).await?;
        let target = input.status.trim().to_lowercase();
        if !is_known_status(&target) {
            return Err(AppError::Validation(format!(
                "unknown order status: {target}"
            )));
        }
        if !can_transition(&order.order_status, &target) {
            let allowed = allowed_transitions(&order.order_status);
            let allowed_text = if allowed.is_empty() {
                "none — this status is terminal".to_string()
            } else {
                allowed.join(", ")
            };
            return Err(AppError::Validation(format!(
                "cannot move an order from {} to {}; allowed transitions: {}",
                order.order_status, target, allowed_text
            )));
        }

        // Money first: a paid order is never cancelled directly.
        if target == ORDER_CANCELLED
            && (order.payment_status == PAYMENT_PAID
                || order.payment_status == PAYMENT_PARTIALLY_REFUNDED)
        {
            return Err(AppError::Conflict(
                "this order is already paid; cancel it through the refund endpoint (POST /admin/orders/{id}/refund) so the customer is refunded first".into(),
            ));
        }

        if target == ORDER_CANCELLED {
            self.release_order_stock(&order, admin_id, "Order cancelled by admin")
                .await?;
            self.restore_coupon(&order).await?;
        }

        let previous = order.order_status.clone();
        order.order_status = target.clone();
        if target == ORDER_SHIPPED {
            order.shipping.shipped_at = Some(DateTime::now());
            if let Some(tracking) = &input.tracking {
                if let Some(provider) = &tracking.provider {
                    order.shipping.provider = Some(provider.clone());
                }
                if let Some(number) = &tracking.tracking_number {
                    order.shipping.tracking_number = Some(number.clone());
                }
                if let Some(url) = &tracking.tracking_url {
                    order.shipping.tracking_url = Some(url.clone());
                }
            }
        }
        if target == ORDER_DELIVERED {
            order.shipping.delivered_at = Some(DateTime::now());
        }
        let note = input
            .note
            .filter(|n| !n.trim().is_empty())
            .unwrap_or_else(|| format!("Status updated to {target}"));
        order.status_history.push(StatusHistoryEntry {
            status: target.clone(),
            changed_by: Some(admin_id),
            note,
            created_at: DateTime::now(),
        });
        order.updated_at = DateTime::now();
        self.orders.replace(&order).await?;

        self.audit
            .record(
                admin_id,
                "order.status_changed",
                "order",
                order.id.map(|i| i.to_hex()).unwrap_or_default(),
                change_doc(&[(
                    "orderStatus",
                    Bson::String(previous),
                    Bson::String(target.clone()),
                )]),
            )
            .await;

        self.get_detail(raw_id).await
    }

    pub async fn update_notes(
        &self,
        admin_id: ObjectId,
        raw_id: &str,
        input: UpdateOrderNotesRequest,
    ) -> AppResult<AdminOrderDetailResponse> {
        let mut order = self.load(raw_id).await?;
        let previous = order.admin_note.clone();
        order.admin_note = input
            .admin_note
            .map(|n| n.trim().to_string())
            .filter(|n| !n.is_empty());
        order.updated_at = DateTime::now();
        self.orders.replace(&order).await?;
        self.audit
            .record(
                admin_id,
                "order.notes_updated",
                "order",
                order.id.map(|i| i.to_hex()).unwrap_or_default(),
                change_doc(&[(
                    "adminNote",
                    previous.map(Bson::String).unwrap_or(Bson::Null),
                    order
                        .admin_note
                        .clone()
                        .map(Bson::String)
                        .unwrap_or(Bson::Null),
                )]),
            )
            .await;
        self.get_detail(raw_id).await
    }

    // -----------------------------------------------------------------
    // Refunds
    // -----------------------------------------------------------------

    pub async fn refund(
        &self,
        admin_id: ObjectId,
        raw_id: &str,
        input: RefundOrderRequest,
    ) -> AppResult<RefundOrderResponse> {
        let mut order = self.load(raw_id).await?;
        let payments = self
            .payments
            .find_all_by_order(order.id.unwrap_or_default())
            .await?;
        // The refundable payment: the most recent one that actually
        // captured money through Stripe.
        let payment = payments
            .iter()
            .rev()
            .find(|p| refund_eligible(&p.status) && p.provider_transaction_id.is_some())
            .cloned()
            .ok_or_else(|| {
                AppError::Validation(
                    "this order has no paid Stripe payment to refund".into(),
                )
            })?;

        let amount = plan_refund(
            payment.amount,
            payment.refunded_amount,
            input.amount_cents,
            input.restock,
        )?;

        // Stripe must be configured BEFORE any state changes.
        let gateway = self.payment_service.gateway();
        if !gateway.is_configured() {
            return Err(AppError::PaymentNotConfigured(
                "set STRIPE_SECRET_KEY to issue refunds".into(),
            ));
        }
        let intent_id = payment.provider_transaction_id.clone().unwrap_or_default();
        let stripe_refund = gateway.create_refund(&intent_id, Some(amount)).await?;

        // Stripe accepted: now persist everything.
        let new_refunded = payment.refunded_amount + amount;
        let full = new_refunded >= payment.amount;
        let new_payment_status = if full {
            STATUS_REFUNDED
        } else {
            STATUS_PARTIALLY_REFUNDED
        };
        let payment_id = payment.id.unwrap_or_default();
        self.payments
            .apply_refund(payment_id, new_refunded, &stripe_refund.id, new_payment_status)
            .await?;

        let previous_order_status = order.order_status.clone();
        let previous_payment_status = order.payment_status.clone();
        order.payment_status = new_payment_status.to_string();
        let mut note = format!(
            "Refund of {amount} cents issued via Stripe ({})",
            stripe_refund.id
        );
        if let Some(reason) = input.reason.as_deref().filter(|r| !r.trim().is_empty()) {
            note.push_str(&format!(": {}", reason.trim()));
        }
        if full {
            let next = order_status_after_full_refund(&order.order_status);
            if next == ORDER_CANCELLED && order.order_status != ORDER_CANCELLED {
                note.push_str(" — order cancelled after full refund");
            }
            order.order_status = next.to_string();
        }
        order.status_history.push(StatusHistoryEntry {
            status: order.order_status.clone(),
            changed_by: Some(admin_id),
            note,
            created_at: DateTime::now(),
        });
        order.updated_at = DateTime::now();
        self.orders.replace(&order).await?;

        if input.restock {
            // plan_refund guarantees this is a full refund; the sale
            // conversion already happened when Stripe confirmed the
            // payment, so the items go back onto the shelf.
            let reason = format!("Order {} refunded; items restocked", order.order_number);
            for item in &order.items {
                let line = CheckoutLine {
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
                self.reservations.restock(&line, &reason, admin_id).await?;
            }
        }

        self.audit
            .record(
                admin_id,
                "order.refunded",
                "order",
                order.id.map(|i| i.to_hex()).unwrap_or_default(),
                change_doc(&[
                    (
                        "paymentStatus",
                        Bson::String(previous_payment_status),
                        Bson::String(new_payment_status.to_string()),
                    ),
                    (
                        "orderStatus",
                        Bson::String(previous_order_status),
                        Bson::String(order.order_status.clone()),
                    ),
                ]),
            )
            .await;

        let updated_payment = self
            .payments
            .find_by_id(payment_id)
            .await?
            .unwrap_or(payment);
        Ok(RefundOrderResponse {
            order: OrderResponse::from(&order),
            payment: AdminPaymentResponse::from(&updated_payment),
            refunded_cents: amount,
            refund_id: stripe_refund.id,
        })
    }

    // -----------------------------------------------------------------
    // Shared compensation helpers (mirroring the customer-cancel path)
    // -----------------------------------------------------------------

    async fn release_order_stock(
        &self,
        order: &Order,
        actor: ObjectId,
        reason: &str,
    ) -> AppResult<()> {
        for item in &order.items {
            let line = CheckoutLine {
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
            self.reservations.release(&line, reason, actor).await?;
        }
        Ok(())
    }

    async fn restore_coupon(&self, order: &Order) -> AppResult<()> {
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
}

/// Build the `createdAt` range document from optional `from`/`to`
/// query values. A date-only `to` covers the whole day.
fn date_range(from: &Option<String>, to: &Option<String>) -> AppResult<Option<Document>> {
    let mut range = doc! {};
    if let Some(from) = from {
        range.insert("$gte", parse_date_bound(from, false)?);
    }
    if let Some(to) = to {
        range.insert("$lt", parse_date_bound(to, true)?);
    }
    Ok(if range.is_empty() { None } else { Some(range) })
}

fn parse_date_bound(value: &str, end: bool) -> AppResult<DateTime> {
    let value = value.trim();
    if value.len() == 10 {
        let date = chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| {
            AppError::Validation(format!("invalid date: {value} (expected YYYY-MM-DD)"))
        })?;
        let date = if end { date + chrono::Duration::days(1) } else { date };
        let millis = date
            .and_hms_opt(0, 0, 0)
            .map(|dt| dt.and_utc().timestamp_millis())
            .unwrap_or(0);
        return Ok(DateTime::from_millis(millis));
    }
    let parsed = chrono::DateTime::parse_from_rfc3339(value).map_err(|_| {
        AppError::Validation(format!("invalid datetime: {value} (expected RFC 3339)"))
    })?;
    Ok(DateTime::from_millis(parsed.timestamp_millis()))
}

/// Escape user input for use inside a MongoDB `$regex`.
pub fn regex_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        if "\\^$.|?*+()[]{}".contains(ch) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refundable_remainder_math() {
        assert_eq!(refundable_remaining(10_000, 0), 10_000);
        assert_eq!(refundable_remaining(10_000, 2_500), 7_500);
        assert_eq!(refundable_remaining(10_000, 10_000), 0);
        assert_eq!(refundable_remaining(10_000, 12_000), 0); // never negative
    }

    #[test]
    fn plan_defaults_to_full_remaining() {
        assert_eq!(plan_refund(10_000, 0, None, false).unwrap(), 10_000);
        assert_eq!(plan_refund(10_000, 4_000, None, false).unwrap(), 6_000);
        assert_eq!(plan_refund(10_000, 4_000, Some(1_500), false).unwrap(), 1_500);
    }

    #[test]
    fn plan_rejects_invalid_amounts() {
        assert!(plan_refund(10_000, 10_000, None, false).is_err()); // fully refunded
        assert!(plan_refund(10_000, 0, Some(0), false).is_err());
        assert!(plan_refund(10_000, 0, Some(-5), false).is_err());
        assert!(plan_refund(10_000, 9_000, Some(1_001), false).is_err()); // exceeds remainder
        assert!(plan_refund(10_000, 0, Some(10_001), false).is_err());
    }

    #[test]
    fn restock_requires_full_refund() {
        assert!(plan_refund(10_000, 0, Some(5_000), true).is_err());
        assert!(plan_refund(10_000, 5_000, None, true).is_ok()); // remaining is full remainder
        assert!(plan_refund(10_000, 0, None, true).is_ok());
    }

    #[test]
    fn refund_eligibility_by_status() {
        assert!(refund_eligible(STATUS_PAID));
        assert!(refund_eligible(STATUS_PARTIALLY_REFUNDED));
        assert!(!refund_eligible("pending"));
        assert!(!refund_eligible("failed"));
        assert!(!refund_eligible(STATUS_REFUNDED));
    }

    #[test]
    fn full_refund_order_status_mapping() {
        assert_eq!(order_status_after_full_refund(ORDER_DELIVERED), ORDER_REFUNDED);
        assert_eq!(order_status_after_full_refund(ORDER_RETURNED), ORDER_REFUNDED);
        assert_eq!(order_status_after_full_refund("pending"), ORDER_CANCELLED);
        assert_eq!(order_status_after_full_refund("shipped"), ORDER_CANCELLED);
    }

    #[test]
    fn date_bounds_parse() {
        let start = parse_date_bound("2026-12-01", false).unwrap();
        let end = parse_date_bound("2026-12-01", true).unwrap();
        assert_eq!(end.timestamp_millis() - start.timestamp_millis(), 86_400_000);
        assert!(parse_date_bound("2026-12-01T10:00:00Z", false).is_ok());
        assert!(parse_date_bound("not-a-date", false).is_err());
    }

    #[test]
    fn regex_escaping() {
        assert_eq!(regex_escape("a.b*c"), "a\\.b\\*c");
        assert_eq!(regex_escape("plain"), "plain");
    }
}
