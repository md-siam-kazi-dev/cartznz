use serde::{Deserialize, Serialize};

use crate::modules::addresses::{dto::AddressInput, model::ShippingAddress};

use super::{
    model::{Order, OrderItem, StatusHistoryEntry},
    pricing::Pricing,
};

fn rfc3339(dt: mongodb::bson::DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

#[derive(Debug, Clone, Serialize)]
pub struct OrderItemResponse {
    pub product_id: String,
    pub variant_id: Option<String>,
    pub name: String,
    pub sku: String,
    pub image: Option<String>,
    pub variant_name: Option<String>,
    pub unit_price: i64,
    pub quantity: i64,
    pub line_total: i64,
}

impl From<&OrderItem> for OrderItemResponse {
    fn from(i: &OrderItem) -> Self {
        Self {
            product_id: i.product_id.to_hex(),
            variant_id: i.variant_id.map(|id| id.to_hex()),
            name: i.name.clone(),
            sku: i.sku.clone(),
            image: i.image.clone(),
            variant_name: i.variant_name.clone(),
            unit_price: i.unit_price,
            quantity: i.quantity,
            line_total: i.line_total,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StatusHistoryResponse {
    pub status: String,
    pub note: String,
    pub created_at: String,
}

impl From<&StatusHistoryEntry> for StatusHistoryResponse {
    fn from(e: &StatusHistoryEntry) -> Self {
        Self {
            status: e.status.clone(),
            note: e.note.clone(),
            created_at: rfc3339(e.created_at),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct OrderResponse {
    pub id: String,
    pub order_number: String,
    pub items: Vec<OrderItemResponse>,
    pub pricing: Pricing,
    pub coupon: Option<super::model::OrderCoupon>,
    pub shipping_address: ShippingAddress,
    pub payment_method: String,
    pub payment_status: String,
    pub order_status: String,
    pub customer_note: Option<String>,
    pub status_history: Vec<StatusHistoryResponse>,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&Order> for OrderResponse {
    fn from(o: &Order) -> Self {
        Self {
            id: o.id.map(|id| id.to_hex()).unwrap_or_default(),
            order_number: o.order_number.clone(),
            items: o.items.iter().map(OrderItemResponse::from).collect(),
            pricing: o.pricing.clone(),
            coupon: o.coupon.clone(),
            shipping_address: o.shipping_address.clone(),
            payment_method: o.payment_method.clone(),
            payment_status: o.payment_status.clone(),
            order_status: o.order_status.clone(),
            customer_note: o.customer_note.clone(),
            status_history: o
                .status_history
                .iter()
                .map(StatusHistoryResponse::from)
                .collect(),
            created_at: rfc3339(o.created_at),
            updated_at: rfc3339(o.updated_at),
        }
    }
}

impl From<Order> for OrderResponse {
    fn from(o: Order) -> Self {
        Self::from(&o)
    }
}

/// Response of POST /orders: the order plus everything the browser
/// needs to finish paying with Stripe.js.
#[derive(Debug, Clone, Serialize)]
pub struct CreateOrderResponse {
    pub order: OrderResponse,
    pub payment_id: String,
    /// Stripe PaymentIntent client secret for the Payment Element.
    pub client_secret: Option<String>,
}

/// Shared address selection for preview + create: a saved address id
/// OR an inline address (exactly one).
#[derive(Debug, Clone, Deserialize)]
pub struct AddressSelection {
    #[serde(default, alias = "addressId")]
    pub address_id: Option<String>,
    #[serde(default, alias = "shippingAddress")]
    pub shipping_address: Option<AddressInput>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PreviewOrderRequest {
    #[serde(flatten)]
    pub address: AddressSelection,
    #[serde(default, alias = "couponCode")]
    pub coupon_code: Option<String>,
    #[serde(default, alias = "customerNote")]
    pub customer_note: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateOrderRequest {
    #[serde(flatten)]
    pub address: AddressSelection,
    #[serde(default, alias = "customerNote")]
    pub customer_note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreviewLineResponse {
    pub product_id: String,
    pub variant_id: Option<String>,
    pub name: String,
    pub sku: String,
    pub image: Option<String>,
    pub variant_name: Option<String>,
    pub unit_price: i64,
    pub quantity: i64,
    pub line_total: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreviewOrderResponse {
    pub items: Vec<PreviewLineResponse>,
    pub pricing: Pricing,
    pub shipping_address: ShippingAddress,
    pub coupon_code: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TrackingResponse {
    pub order_id: String,
    pub order_number: String,
    pub order_status: String,
    pub payment_status: String,
    pub timeline: Vec<StatusHistoryResponse>,
}

// ---------------------------------------------------------------------------
// Admin (Phase 5)
// ---------------------------------------------------------------------------

/// Customer identity attached to admin order views.
#[derive(Debug, Clone, Serialize)]
pub struct AdminCustomerSummary {
    pub id: String,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub created_at: String,
}

/// One payment record as shown to admins, including the Stripe
/// PaymentIntent id and refund state.
#[derive(Debug, Clone, Serialize)]
pub struct AdminPaymentResponse {
    pub id: String,
    pub provider: String,
    pub payment_method: String,
    pub provider_transaction_id: Option<String>,
    pub amount: i64,
    pub refunded_amount: i64,
    pub refund_ids: Vec<String>,
    pub currency: String,
    pub status: String,
    pub paid_at: Option<String>,
    pub created_at: String,
}

impl From<&crate::modules::payments::model::Payment> for AdminPaymentResponse {
    fn from(p: &crate::modules::payments::model::Payment) -> Self {
        Self {
            id: p.id.map(|id| id.to_hex()).unwrap_or_default(),
            provider: p.provider.clone(),
            payment_method: p.payment_method.clone(),
            provider_transaction_id: p.provider_transaction_id.clone(),
            amount: p.amount,
            refunded_amount: p.refunded_amount,
            refund_ids: p.refund_ids.clone(),
            currency: p.currency.clone(),
            status: p.status.clone(),
            paid_at: p.paid_at.map(rfc3339),
            created_at: rfc3339(p.created_at),
        }
    }
}

/// Admin order list row: the customer-facing order shape plus who
/// placed it.
#[derive(Debug, Clone, Serialize)]
pub struct AdminOrderListItem {
    #[serde(flatten)]
    pub order: OrderResponse,
    pub user_id: String,
    pub customer_name: String,
    pub customer_email: String,
}

/// Shipping/tracking info with string dates (the raw model uses BSON
/// datetimes, which do not serialize to plain JSON strings).
#[derive(Debug, Clone, Serialize)]
pub struct AdminShippingResponse {
    pub provider: Option<String>,
    pub tracking_number: Option<String>,
    pub tracking_url: Option<String>,
    pub shipped_at: Option<String>,
    pub delivered_at: Option<String>,
}

impl From<&super::model::ShippingInfo> for AdminShippingResponse {
    fn from(s: &super::model::ShippingInfo) -> Self {
        Self {
            provider: s.provider.clone(),
            tracking_number: s.tracking_number.clone(),
            tracking_url: s.tracking_url.clone(),
            shipped_at: s.shipped_at.map(rfc3339),
            delivered_at: s.delivered_at.map(rfc3339),
        }
    }
}

/// Admin order detail: everything on the order (including the
/// internal note and shipping/tracking info customers don't see in
/// this shape), the customer, its payment records, and the status
/// transitions the state machine currently allows — so the admin UI
/// never hardcodes the machine.
#[derive(Debug, Clone, Serialize)]
pub struct AdminOrderDetailResponse {
    #[serde(flatten)]
    pub order: OrderResponse,
    pub user_id: String,
    pub admin_note: Option<String>,
    pub shipping: AdminShippingResponse,
    pub customer: AdminCustomerSummary,
    pub payments: Vec<AdminPaymentResponse>,
    pub allowed_transitions: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AdminOrderQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default, alias = "orderStatus")]
    pub order_status: Option<String>,
    #[serde(default, alias = "paymentStatus")]
    pub payment_status: Option<String>,
    /// ISO date (`2026-12-01`) or datetime; inclusive lower bound on
    /// `createdAt`.
    #[serde(default)]
    pub from: Option<String>,
    /// ISO date or datetime; a date-only value means the whole day.
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub page: Option<u64>,
    #[serde(default)]
    pub limit: Option<u64>,
}

impl AdminOrderQuery {
    /// Pagination as the shared value type. `page`/`limit` are direct
    /// fields rather than a `#[serde(flatten)]` PaginationParams:
    /// serde_urlencoded cannot coerce numbers inside a flattened
    /// struct ("invalid type: string \"1\", expected u64"), which
    /// made every paginated admin request fail with 400.
    pub fn pagination(&self) -> crate::common::pagination::PaginationParams {
        crate::common::pagination::PaginationParams {
            page: self.page.unwrap_or(1),
            limit: self.limit.unwrap_or(20),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TrackingInput {
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default, alias = "trackingNumber")]
    pub tracking_number: Option<String>,
    #[serde(default, alias = "trackingUrl")]
    pub tracking_url: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateOrderStatusRequest {
    pub status: String,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub tracking: Option<TrackingInput>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateOrderNotesRequest {
    #[serde(default, alias = "adminNote")]
    pub admin_note: Option<String>,
}

/// Refund request (Phase 5). All amounts are integer USD cents.
/// `amount_cents` omitted means "refund the full remaining amount".
#[derive(Debug, Clone, Deserialize)]
pub struct RefundOrderRequest {
    #[serde(default, alias = "amountCents")]
    pub amount_cents: Option<i64>,
    #[serde(default)]
    pub restock: bool,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RefundOrderResponse {
    pub order: OrderResponse,
    pub payment: AdminPaymentResponse,
    /// The amount refunded by this call, in cents.
    pub refunded_cents: i64,
    /// Stripe refund id (`re_...`).
    pub refund_id: String,
}
