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
