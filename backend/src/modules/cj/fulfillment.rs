//! CJ order fulfillment (Batch B): the bridge between a paid
//! Cartznz order and a CJ dropshipping order.
//!
//! Money safety: creating a CJ order and paying it are ADMIN-CLICK
//! actions only. Nothing in checkout, the Stripe webhook, or any
//! background job calls into this module — every method here runs
//! because an admin pressed a button in the order detail page, and
//! paying (which spends the store's real CJ balance) additionally
//! requires the two-step confirm in the UI. CJ calls happen only on
//! those clicks, which also keeps CJ's points budget intact.
//!
//! State lives in the `cj_fulfillments` collection, one document
//! per local order. The local order itself is touched in exactly
//! one place: sync copies CJ's tracking number (and carrier) onto
//! `order.shipping`, the same fields the admin order UI edits.

use std::collections::HashMap;

use mongodb::{
    bson::{doc, oid::ObjectId, Bson, DateTime},
    Collection,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    common::errors::{AppError, AppResult},
    modules::{
        audit::{model::change_doc, service::AuditService},
        orders::{
            model::{Order, StatusHistoryEntry},
            repository::OrderRepository,
        },
        products::{model::Product, repository::ProductRepository},
        users::repository::UserRepository,
    },
};

use super::{
    client::{not_configured_error, CjClient},
    dto::{
        CjBalanceResponse, CjFreightQuoteResponse, CjFulfillmentResponse,
        CjFulfillmentViewResponse, CreateCjOrderRequest, FreightQuoteRequest,
    },
    mapping::{self, CjFreightItem},
};

// ---------------------------------------------------------------------------
// Fulfillment record
// ---------------------------------------------------------------------------

/// Implicit state of an order with no record yet — reported by the
/// service logic, never stored.
pub const STATUS_NOT_SENT: &str = "not_sent";
pub const STATUS_CREATED: &str = "created";
pub const STATUS_CONFIRMED: &str = "confirmed";
pub const STATUS_PAID: &str = "paid";
pub const STATUS_PROCESSING: &str = "processing";
pub const STATUS_SHIPPED: &str = "shipped";
pub const STATUS_DELIVERED: &str = "delivered";
pub const STATUS_CANCELLED: &str = "cancelled";
pub const STATUS_FAILED: &str = "failed";

/// One local order's CJ fulfillment state (`cj_fulfillments`
/// collection, unique on `orderId`). Money is integer USD cents,
/// converted from CJ's decimal strings in mapping.rs.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CjFulfillment {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub order_id: ObjectId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cj_order_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cj_order_code: Option<String>,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logistics_name: Option<String>,
    /// The chosen freight quote's total postage, in cents.
    #[serde(default)]
    pub freight_cents: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cj_total_cents: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_number: Option<String>,
    #[serde(default)]
    pub sandbox: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
    pub created_at: DateTime,
    pub updated_at: DateTime,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<DateTime>,
}

#[derive(Clone)]
pub struct CjFulfillmentRepository {
    collection: Collection<CjFulfillment>,
}

impl CjFulfillmentRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<CjFulfillment>("cj_fulfillments"),
        }
    }

    pub async fn find_by_order_id(
        &self,
        order_id: ObjectId,
    ) -> AppResult<Option<CjFulfillment>> {
        Ok(self
            .collection
            .find_one(doc! { "orderId": order_id })
            .await?)
    }

    /// Insert or replace the record, keyed by its `order_id`.
    /// Returns the stored record (with `_id` populated).
    pub async fn upsert(&self, record: &CjFulfillment) -> AppResult<CjFulfillment> {
        let mut stored = record.clone();
        match record.id {
            Some(id) => {
                self.collection
                    .replace_one(doc! { "_id": id }, record)
                    .await?;
            }
            None => {
                // Reuse an existing document for this order if one
                // appeared without an id in hand (defensive: the
                // unique index makes a second insert fail loudly
                // instead of duplicating).
                if let Some(existing) = self.find_by_order_id(record.order_id).await? {
                    stored.id = existing.id;
                    stored.created_at = existing.created_at;
                    let id = stored.id.ok_or_else(|| {
                        AppError::Internal("fulfillment record has no id".into())
                    })?;
                    self.collection
                        .replace_one(doc! { "_id": id }, &stored)
                        .await?;
                } else {
                    let result = self.collection.insert_one(record).await?;
                    stored.id = result.inserted_id.as_object_id();
                }
            }
        }
        Ok(stored)
    }
}

// ---------------------------------------------------------------------------
// Pure payload building (unit-tested without a DB)
// ---------------------------------------------------------------------------

/// One CJ order line: a CJ variant id and the total quantity the
/// local order needs of it.
#[derive(Debug, Clone, PartialEq)]
pub struct CjOrderLine {
    pub cj_variant_id: String,
    pub quantity: i64,
}

/// Resolve a local order's lines to CJ variant ids. An item counts
/// as CJ-linked only when its product was imported from CJ AND the
/// item's variant carries a `cj_variant_id` — everything else
/// (plain products, variant-less imports) is skipped. Quantities
/// aggregate per variant id.
pub fn cj_order_lines(
    order: &Order,
    products: &HashMap<ObjectId, &Product>,
) -> Vec<CjOrderLine> {
    let mut lines: Vec<CjOrderLine> = Vec::new();
    for item in &order.items {
        let Some(product) = products.get(&item.product_id) else {
            continue;
        };
        if product.cj_product_id.is_none() {
            continue;
        }
        let Some(variant_id) = item.variant_id else {
            continue;
        };
        let Some(variant) = product.variants.iter().find(|v| v.id == variant_id) else {
            continue;
        };
        let Some(cj_variant_id) = variant.cj_variant_id.clone() else {
            continue;
        };
        match lines.iter_mut().find(|l| l.cj_variant_id == cj_variant_id) {
            Some(line) => line.quantity += item.quantity,
            None => lines.push(CjOrderLine {
                cj_variant_id,
                quantity: item.quantity,
            }),
        }
    }
    lines
}

/// Build the `POST /shopping/order/createOrderV3` payload from a
/// local order: CJ items, the shipping-address snapshot mapped to
/// CJ's shape (full name split on the first space), the store's own
/// order number as the idempotency-friendly reference, and the
/// sandbox flag (1 = CJ test order).
pub fn build_create_payload(
    order: &Order,
    lines: &[CjOrderLine],
    logistics_name: &str,
    sandbox: bool,
    customer_email: &str,
) -> Value {
    let address = &order.shipping_address;
    let (first_name, last_name) = mapping::split_full_name(&address.full_name);
    json!({
        "products": lines
            .iter()
            .map(|line| json!({ "vid": line.cj_variant_id, "quantity": line.quantity }))
            .collect::<Vec<_>>(),
        "shippingAddress": {
            "firstName": first_name,
            "lastName": last_name,
            "country": address.country,
            "countryCode": mapping::country_code(&address.country).unwrap_or_default(),
            "state": address.state,
            "city": address.city,
            "address": address.address_line1,
            "address2": address.address_line2.clone().unwrap_or_default(),
            "zip": address.postal_code,
            "phone": address.phone,
            "email": customer_email,
        },
        "logisticsName": logistics_name,
        "platformOrderId": order.id.map(|id| id.to_hex()).unwrap_or_default(),
        "storeOrderNumber": order.order_number,
        "isSandbox": if sandbox { 1 } else { 0 },
    })
}

/// Whether a sync result may move the fulfillment from `current` to
/// `mapped`: CJ statuses never move a fulfillment backwards out of
/// a paid state into `created` (a stale or out-of-order CJ answer
/// must not un-pay an order).
fn sync_status_allowed(current: &str, mapped: &str) -> bool {
    if mapped == STATUS_CREATED {
        matches!(current, STATUS_CREATED | STATUS_FAILED)
    } else {
        true
    }
}

// ---------------------------------------------------------------------------
// Service
// ---------------------------------------------------------------------------

pub struct CjFulfillmentService<'a, C: CjClient> {
    client: &'a C,
    orders: OrderRepository,
    products: ProductRepository,
    fulfillments: CjFulfillmentRepository,
    users: UserRepository,
    audit: AuditService,
}

impl<'a, C: CjClient> CjFulfillmentService<'a, C> {
    pub fn new(db: &mongodb::Database, client: &'a C) -> Self {
        Self {
            client,
            orders: OrderRepository::new(db),
            products: ProductRepository::new(db),
            fulfillments: CjFulfillmentRepository::new(db),
            users: UserRepository::new(db),
            audit: AuditService::new(db),
        }
    }

    async fn ensure_configured(&self) -> AppResult<()> {
        if self.client.configured().await? {
            Ok(())
        } else {
            Err(not_configured_error())
        }
    }

    async fn load_order(&self, raw_id: &str) -> AppResult<Order> {
        let id = ObjectId::parse_str(raw_id)
            .map_err(|_| AppError::NotFound("order not found".to_string()))?;
        self.orders
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("order not found".to_string()))
    }

    /// The order's CJ lines, loading each referenced product once.
    async fn lines_for(&self, order: &Order) -> AppResult<Vec<CjOrderLine>> {
        let mut products: HashMap<ObjectId, Product> = HashMap::new();
        for item in &order.items {
            if !products.contains_key(&item.product_id) {
                if let Some(product) = self.products.find_by_id(item.product_id).await? {
                    products.insert(item.product_id, product);
                }
            }
        }
        let by_ref: HashMap<ObjectId, &Product> =
            products.iter().map(|(id, p)| (*id, p)).collect();
        Ok(cj_order_lines(order, &by_ref))
    }

    async fn require_record(&self, order_id: ObjectId) -> AppResult<CjFulfillment> {
        self.fulfillments
            .find_by_order_id(order_id)
            .await?
            .ok_or_else(|| {
                AppError::NotFound(
                    "this order has not been sent to CJ yet".to_string(),
                )
            })
    }

    fn require_cj_order_id(record: &CjFulfillment) -> AppResult<String> {
        record
            .cj_order_id
            .clone()
            .filter(|id| !id.trim().is_empty())
            .ok_or_else(|| {
                AppError::Validation(
                    "the CJ fulfillment has no CJ order id — create the CJ order first"
                        .into(),
                )
            })
    }

    /// The destination country code for an order, or a clear
    /// validation error naming the stored country text.
    fn destination_code(order: &Order) -> AppResult<String> {
        mapping::country_code(&order.shipping_address.country).ok_or_else(|| {
            AppError::Validation(format!(
                "the order's shipping country \"{}\" could not be matched to a country code CJ understands",
                order.shipping_address.country
            ))
        })
    }

    // -- Read ------------------------------------------------------

    /// Panel payload: local facts (has CJ items, stored record)
    /// always resolve; the live CJ balance is best-effort so the
    /// panel renders even when CJ is unreachable or unconnected.
    pub async fn view(&self, raw_order_id: &str) -> AppResult<CjFulfillmentViewResponse> {
        let order = self.load_order(raw_order_id).await?;
        let order_id = order.id.unwrap_or_default();
        let lines = self.lines_for(&order).await?;
        let record = self.fulfillments.find_by_order_id(order_id).await?;
        let configured = self.client.configured().await.unwrap_or(false);
        let balance = if configured {
            self.client
                .get_balance()
                .await
                .ok()
                .map(|b| CjBalanceResponse::from(&b))
        } else {
            None
        };
        Ok(CjFulfillmentViewResponse {
            configured,
            has_cj_items: !lines.is_empty(),
            fulfillment: record.as_ref().map(CjFulfillmentResponse::from),
            balance,
        })
    }

    // -- Freight ---------------------------------------------------

    pub async fn freight(
        &self,
        raw_order_id: &str,
        input: FreightQuoteRequest,
    ) -> AppResult<Vec<CjFreightQuoteResponse>> {
        self.ensure_configured().await?;
        let order = self.load_order(raw_order_id).await?;
        let lines = self.lines_for(&order).await?;
        if lines.is_empty() {
            return Err(AppError::Validation(
                "this order contains no CJ-linked items to quote freight for".into(),
            ));
        }
        let end_code = Self::destination_code(&order)?;
        let start_code = input
            .start_country_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_ascii_uppercase)
            .unwrap_or_else(|| "CN".to_string());
        if start_code.len() != 2 || !start_code.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(AppError::Validation(format!(
                "start_country_code \"{start_code}\" is not a 2-letter country code"
            )));
        }
        let items: Vec<CjFreightItem> = lines
            .iter()
            .map(|line| CjFreightItem {
                cj_variant_id: line.cj_variant_id.clone(),
                quantity: line.quantity,
            })
            .collect();
        let quotes = self
            .client
            .freight_calculate(
                &start_code,
                &end_code,
                &items,
                Some(order.shipping_address.postal_code.as_str()),
            )
            .await?;
        if quotes.is_empty() {
            return Err(AppError::Validation(format!(
                "CJ returned no shipping options to {} — the items may not ship there",
                order.shipping_address.country
            )));
        }
        Ok(quotes.iter().map(CjFreightQuoteResponse::from).collect())
    }

    // -- Create ----------------------------------------------------

    pub async fn create(
        &self,
        admin_id: ObjectId,
        raw_order_id: &str,
        input: CreateCjOrderRequest,
    ) -> AppResult<CjFulfillmentResponse> {
        self.ensure_configured().await?;
        let order = self.load_order(raw_order_id).await?;
        let order_id = order.id.unwrap_or_default();
        let logistics_name = input.logistics_name.trim().to_string();
        if logistics_name.is_empty() {
            return Err(AppError::Validation("logistics_name is required".into()));
        }
        let lines = self.lines_for(&order).await?;
        if lines.is_empty() {
            return Err(AppError::Validation(
                "this order contains no CJ-linked items to send to CJ".into(),
            ));
        }
        // Fail before spending a CJ call on an address CJ cannot use.
        Self::destination_code(&order)?;
        if order.shipping_address.full_name.trim().is_empty() {
            return Err(AppError::Validation(
                "the order's shipping address has no recipient name".into(),
            ));
        }

        let existing = self.fulfillments.find_by_order_id(order_id).await?;
        if let Some(record) = &existing {
            if record.status != STATUS_FAILED && record.status != STATUS_CANCELLED {
                return Err(AppError::Conflict(format!(
                    "a CJ order already exists for this order (status: {}) — only a failed or cancelled fulfillment can be created again",
                    record.status
                )));
            }
        }

        let customer_email = self
            .users
            .find_by_id(order.user_id)
            .await
            .ok()
            .flatten()
            .map(|user| user.email)
            .unwrap_or_default();
        let payload = build_create_payload(
            &order,
            &lines,
            &logistics_name,
            input.sandbox,
            &customer_email,
        );
        let created = self.client.create_order(&payload).await?;

        let now = DateTime::now();
        let (status, last_error) = if created.cj_order_id.trim().is_empty() {
            (
                STATUS_FAILED.to_string(),
                Some(
                    "CJ accepted the request but returned no order id — check CJ before retrying"
                        .to_string(),
                ),
            )
        } else {
            (
                mapping::fulfillment_status_for_cj(&created.status)
                    .unwrap_or(STATUS_CREATED)
                    .to_string(),
                None,
            )
        };
        let record = CjFulfillment {
            id: existing.as_ref().and_then(|r| r.id),
            order_id,
            cj_order_id: if created.cj_order_id.trim().is_empty() {
                None
            } else {
                Some(created.cj_order_id.clone())
            },
            cj_order_code: created.order_code.clone(),
            status: status.clone(),
            logistics_name: Some(logistics_name),
            freight_cents: input.freight_cents.unwrap_or(0).max(0),
            cj_total_cents: created.total_cents,
            tracking_number: None,
            sandbox: input.sandbox,
            last_error,
            created_at: existing
                .as_ref()
                .map(|r| r.created_at)
                .unwrap_or(now),
            updated_at: now,
            last_synced_at: None,
        };
        let stored = self.fulfillments.upsert(&record).await?;
        self.audit
            .record(
                admin_id,
                "cj.order_created",
                "order",
                order_id.to_hex(),
                change_doc(&[(
                    "cjStatus",
                    Bson::String(
                        existing
                            .as_ref()
                            .map(|r| r.status.clone())
                            .unwrap_or_else(|| STATUS_NOT_SENT.to_string()),
                    ),
                    Bson::String(status),
                )]),
            )
            .await;
        Ok(CjFulfillmentResponse::from(&stored))
    }

    // -- Confirm + pay ----------------------------------------------

    /// Confirm the CJ order (when still `created`), then pay it
    /// from the CJ balance. The confirmed state is persisted BEFORE
    /// the pay call, so a pay failure (e.g. insufficient balance)
    /// leaves the record `confirmed` with the error recorded — the
    /// admin can top up and click again, and the retry pays without
    /// re-confirming.
    pub async fn confirm_pay(
        &self,
        admin_id: ObjectId,
        raw_order_id: &str,
    ) -> AppResult<CjFulfillmentResponse> {
        self.ensure_configured().await?;
        let order = self.load_order(raw_order_id).await?;
        let order_id = order.id.unwrap_or_default();
        let mut record = self.require_record(order_id).await?;
        let cj_order_id = Self::require_cj_order_id(&record)?;
        let previous_status = record.status.clone();
        match record.status.as_str() {
            STATUS_CREATED | STATUS_CONFIRMED => {}
            STATUS_PAID | STATUS_PROCESSING | STATUS_SHIPPED | STATUS_DELIVERED => {
                return Err(AppError::Conflict(
                    "this CJ order is already paid".into(),
                ));
            }
            other => {
                return Err(AppError::Validation(format!(
                    "a CJ order with status \"{other}\" cannot be paid"
                )));
            }
        }

        if record.status == STATUS_CREATED {
            if let Err(err) = self.client.confirm_order(&cj_order_id).await {
                record.last_error = Some(err.to_string());
                record.updated_at = DateTime::now();
                self.fulfillments.upsert(&record).await?;
                return Err(err);
            }
            record.status = STATUS_CONFIRMED.to_string();
            record.last_error = None;
            record.updated_at = DateTime::now();
            self.fulfillments.upsert(&record).await?;
        }

        if let Err(err) = self.client.pay_balance(&cj_order_id).await {
            record.last_error = Some(err.to_string());
            record.updated_at = DateTime::now();
            self.fulfillments.upsert(&record).await?;
            return Err(err);
        }
        record.status = STATUS_PAID.to_string();
        record.last_error = None;
        record.updated_at = DateTime::now();
        let stored = self.fulfillments.upsert(&record).await?;
        self.audit
            .record(
                admin_id,
                "cj.order_paid",
                "order",
                order_id.to_hex(),
                change_doc(&[(
                    "cjStatus",
                    Bson::String(previous_status),
                    Bson::String(STATUS_PAID.to_string()),
                )]),
            )
            .await;
        Ok(CjFulfillmentResponse::from(&stored))
    }

    // -- Sync --------------------------------------------------------

    /// Pull the CJ order's current state: map its status, and copy
    /// any tracking number onto the fulfillment AND the local
    /// order's `shipping` — the same fields the admin order UI
    /// edits, with a timeline note when tracking first appears or
    /// changes. The local order's own status is never changed here.
    pub async fn sync(
        &self,
        admin_id: ObjectId,
        raw_order_id: &str,
    ) -> AppResult<CjFulfillmentResponse> {
        self.ensure_configured().await?;
        let mut order = self.load_order(raw_order_id).await?;
        let order_id = order.id.unwrap_or_default();
        let mut record = self.require_record(order_id).await?;
        let cj_order_id = Self::require_cj_order_id(&record)?;

        let detail = self.client.order_detail(&cj_order_id).await?;

        if let Some(mapped) = mapping::fulfillment_status_for_cj(&detail.raw_status) {
            if sync_status_allowed(&record.status, mapped) {
                record.status = mapped.to_string();
            }
        }
        if let Some(logistics) = detail
            .logistics_name
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            record.logistics_name = Some(logistics.to_string());
        }
        if let Some(total) = detail.total_cents {
            record.cj_total_cents = Some(total);
        }
        if let Some(tracking) = detail
            .tracking_number
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            record.tracking_number = Some(tracking.to_string());
            if order.shipping.tracking_number.as_deref() != Some(tracking) {
                order.shipping.tracking_number = Some(tracking.to_string());
                if order.shipping.provider.is_none() {
                    order.shipping.provider = detail.logistics_name.clone();
                }
                order.status_history.push(StatusHistoryEntry {
                    status: order.order_status.clone(),
                    changed_by: Some(admin_id),
                    note: format!("Tracking synced from CJ: {tracking}"),
                    created_at: DateTime::now(),
                });
                order.updated_at = DateTime::now();
                self.orders.replace(&order).await?;
            }
        }
        record.last_error = None;
        record.last_synced_at = Some(DateTime::now());
        record.updated_at = DateTime::now();
        let stored = self.fulfillments.upsert(&record).await?;
        Ok(CjFulfillmentResponse::from(&stored))
    }

    // -- Cancel ------------------------------------------------------

    /// Cancel the CJ order — only while it is unpaid (`created`).
    /// CJ's own refusal (e.g. already processing) surfaces as the
    /// error and is recorded; the local order is never touched.
    pub async fn cancel(
        &self,
        admin_id: ObjectId,
        raw_order_id: &str,
    ) -> AppResult<CjFulfillmentResponse> {
        self.ensure_configured().await?;
        let order = self.load_order(raw_order_id).await?;
        let order_id = order.id.unwrap_or_default();
        let mut record = self.require_record(order_id).await?;
        if record.status != STATUS_CREATED {
            return Err(AppError::Validation(format!(
                "only an unpaid CJ order (status \"created\") can be cancelled — this one is \"{}\"",
                record.status
            )));
        }
        let cj_order_id = Self::require_cj_order_id(&record)?;
        if let Err(err) = self.client.cancel_order(&cj_order_id).await {
            record.last_error = Some(err.to_string());
            record.updated_at = DateTime::now();
            self.fulfillments.upsert(&record).await?;
            return Err(err);
        }
        record.status = STATUS_CANCELLED.to_string();
        record.last_error = None;
        record.updated_at = DateTime::now();
        let stored = self.fulfillments.upsert(&record).await?;
        self.audit
            .record(
                admin_id,
                "cj.order_cancelled",
                "order",
                order_id.to_hex(),
                change_doc(&[(
                    "cjStatus",
                    Bson::String(STATUS_CREATED.to_string()),
                    Bson::String(STATUS_CANCELLED.to_string()),
                )]),
            )
            .await;
        Ok(CjFulfillmentResponse::from(&stored))
    }
}

#[cfg(test)]
mod tests {
    //! Pure payload tests run anywhere; service tests use a
    //! recording mock client plus a throwaway MongoDB and skip
    //! cleanly when no MongoDB is reachable (same pattern as the
    //! catalog service tests).
    use super::*;
    use crate::modules::{
        addresses::model::ShippingAddress,
        cj::mapping::{
            CjBalance, CjCategoryNode, CjCreatedOrder, CjOrderDetailInfo,
            CjProductDetail, CjProductStock, CjSearchItem, CjVariantStock,
            CjWarehouse,
        },
        orders::{model::OrderItem, pricing::Pricing},
        products::model::{Inventory, ProductImage, Rating, Seo},
    };
    use std::{
        collections::BTreeMap,
        future::Future,
        sync::{Arc, Mutex},
    };

    // -- Fixtures ---------------------------------------------------

    fn product_with_variant(cj_linked: bool) -> Product {
        let variant_id = ObjectId::new();
        Product {
            id: Some(ObjectId::new()),
            name: "Winter Kids Balaclava".to_string(),
            slug: format!("balaclava-{}", ObjectId::new().to_hex()),
            description: String::new(),
            short_description: String::new(),
            category_id: ObjectId::new(),
            sku: "CJYD123456".to_string(),
            images: Vec::<ProductImage>::new(),
            price: 930,
            compare_at_price: None,
            currency: "USD".to_string(),
            has_variants: true,
            variants: vec![crate::modules::products::model::ProductVariant {
                id: variant_id,
                sku: "CJYD123456-WHT".to_string(),
                name: "Color:White".to_string(),
                attributes: BTreeMap::new(),
                price: 930,
                compare_at_price: None,
                inventory: Inventory::default(),
                is_active: true,
                cj_variant_id: if cj_linked {
                    Some("CJ-VID-1".to_string())
                } else {
                    None
                },
                cj_cost_cents: Some(620),
            }],
            inventory: Inventory::default(),
            attributes: BTreeMap::new(),
            tags: Vec::new(),
            status: "active".to_string(),
            is_featured: false,
            seo: Seo::default(),
            rating: Rating::default(),
            in_stock: true,
            cj_product_id: if cj_linked {
                Some("CJ-PID-1".to_string())
            } else {
                None
            },
            cj_cost_cents: Some(620),
            cj_last_synced_at: None,
            cj_auto_price: true,
            created_at: DateTime::now(),
            updated_at: DateTime::now(),
        }
    }

    fn order_with_items(items: Vec<OrderItem>) -> Order {
        Order {
            id: Some(ObjectId::new()),
            order_number: "CZ-20261206-000001".to_string(),
            user_id: ObjectId::new(),
            items,
            pricing: Pricing {
                subtotal: 1860,
                discount: 0,
                shipping_cost: 999,
                tax: 0,
                total: 2859,
                currency: "USD".to_string(),
            },
            coupon: None,
            shipping_address: ShippingAddress {
                full_name: "Mary Jane Watson".to_string(),
                phone: "+1 555 0100".to_string(),
                address_line1: "12 Main St".to_string(),
                address_line2: None,
                city: "Springfield".to_string(),
                state: "IL".to_string(),
                postal_code: "62701".to_string(),
                country: "United States".to_string(),
            },
            payment_method: "stripe_card".to_string(),
            payment_status: "paid".to_string(),
            order_status: "confirmed".to_string(),
            shipping: Default::default(),
            customer_note: None,
            admin_note: None,
            idempotency_key: "test-key".to_string(),
            status_history: Vec::new(),
            created_at: DateTime::now(),
            updated_at: DateTime::now(),
        }
    }

    fn item(product: &Product, quantity: i64) -> OrderItem {
        OrderItem {
            product_id: product.id.unwrap(),
            variant_id: product.variants.first().map(|v| v.id),
            name: product.name.clone(),
            sku: "CJYD123456-WHT".to_string(),
            image: None,
            variant_name: Some("Color:White".to_string()),
            unit_price: 930,
            quantity,
            line_total: 930 * quantity,
            track_inventory: true,
        }
    }

    // -- Pure payload tests ------------------------------------------

    #[test]
    fn payload_includes_only_cj_items_and_splits_the_name() {
        let cj_product = product_with_variant(true);
        let plain_product = product_with_variant(false);
        let order = order_with_items(vec![
            item(&cj_product, 2),
            item(&plain_product, 1),
            item(&cj_product, 1), // same variant again: quantities aggregate
        ]);
        let mut products: HashMap<ObjectId, &Product> = HashMap::new();
        products.insert(cj_product.id.unwrap(), &cj_product);
        products.insert(plain_product.id.unwrap(), &plain_product);

        let lines = cj_order_lines(&order, &products);
        assert_eq!(
            lines,
            vec![CjOrderLine {
                cj_variant_id: "CJ-VID-1".to_string(),
                quantity: 3,
            }],
            "only the CJ-linked variant is included, quantities aggregated"
        );

        let payload = build_create_payload(&order, &lines, "CJPacket Fast Line", true, "mary@example.com");
        let products_json = payload["products"].as_array().unwrap();
        assert_eq!(products_json.len(), 1);
        assert_eq!(products_json[0]["vid"], "CJ-VID-1");
        assert_eq!(products_json[0]["quantity"], 3);
        let address = &payload["shippingAddress"];
        assert_eq!(address["firstName"], "Mary");
        assert_eq!(address["lastName"], "Jane Watson", "split on the FIRST space");
        assert_eq!(address["country"], "United States");
        assert_eq!(address["countryCode"], "US");
        assert_eq!(address["address"], "12 Main St");
        assert_eq!(address["zip"], "62701");
        assert_eq!(address["email"], "mary@example.com");
        assert_eq!(payload["logisticsName"], "CJPacket Fast Line");
        assert_eq!(payload["storeOrderNumber"], "CZ-20261206-000001");
        assert_eq!(payload["isSandbox"], 1, "sandbox flag is sent as 1 for a test order");

        let live = build_create_payload(&order, &lines, "CJPacket Fast Line", false, "mary@example.com");
        assert_eq!(live["isSandbox"], 0);
    }

    #[test]
    fn sync_never_regresses_a_paid_fulfillment_to_created() {
        assert!(sync_status_allowed(STATUS_CREATED, STATUS_CREATED));
        assert!(sync_status_allowed(STATUS_FAILED, STATUS_CREATED));
        assert!(!sync_status_allowed(STATUS_PAID, STATUS_CREATED));
        assert!(!sync_status_allowed(STATUS_SHIPPED, STATUS_CREATED));
        assert!(sync_status_allowed(STATUS_PAID, STATUS_PROCESSING));
        assert!(sync_status_allowed(STATUS_CREATED, STATUS_CANCELLED));
    }

    // -- Mock client --------------------------------------------------

    /// Recording mock: every Batch B call is logged, pay can be
    /// made to fail, and the order-detail answer is configurable.
    struct MockFulfillmentClient {
        calls: Arc<Mutex<Vec<String>>>,
        fail_pay: Arc<Mutex<bool>>,
        detail: Arc<Mutex<CjOrderDetailInfo>>,
    }

    impl MockFulfillmentClient {
        fn new() -> Self {
            Self {
                calls: Arc::new(Mutex::new(Vec::new())),
                fail_pay: Arc::new(Mutex::new(false)),
                detail: Arc::new(Mutex::new(CjOrderDetailInfo {
                    cj_order_id: "SD-1".to_string(),
                    order_code: Some("SD-1".to_string()),
                    raw_status: "UNPAID".to_string(),
                    tracking_number: None,
                    logistics_name: Some("CJPacket Fast Line".to_string()),
                    total_cents: Some(2375),
                })),
            }
        }

        fn calls(&self) -> Vec<String> {
            self.calls.lock().unwrap().clone()
        }

        fn log(&self, call: &str) {
            self.calls.lock().unwrap().push(call.to_string());
        }
    }

    impl CjClient for MockFulfillmentClient {
        fn configured(&self) -> impl Future<Output = AppResult<bool>> + Send {
            async move { Ok(true) }
        }

        fn exchange_api_key(
            &self,
            _api_key: &str,
        ) -> impl Future<Output = AppResult<crate::modules::cj::client::CjTokenPair>> + Send {
            async move { Err(AppError::ServiceUnavailable("mock".into())) }
        }

        fn logout(&self, _access_token: &str) -> impl Future<Output = AppResult<()>> + Send {
            async move { Ok(()) }
        }

        fn search(
            &self,
            _query: &str,
            _page: u32,
            _size: u32,
            _category_id: Option<&str>,
        ) -> impl Future<Output = AppResult<Vec<CjSearchItem>>> + Send {
            async move { Ok(Vec::new()) }
        }

        fn product_detail(
            &self,
            _cj_product_id: &str,
        ) -> impl Future<Output = AppResult<CjProductDetail>> + Send {
            async move { Err(AppError::NotFound("mock".into())) }
        }

        fn categories(&self) -> impl Future<Output = AppResult<Vec<CjCategoryNode>>> + Send {
            async move { Ok(Vec::new()) }
        }

        fn warehouses(&self) -> impl Future<Output = AppResult<Vec<CjWarehouse>>> + Send {
            async move { Ok(Vec::new()) }
        }

        fn inventory_by_pid(
            &self,
            cj_product_id: &str,
        ) -> impl Future<Output = AppResult<CjProductStock>> + Send {
            let pid = cj_product_id.to_string();
            async move {
                Ok(CjProductStock {
                    cj_product_id: pid,
                    total: 0,
                    variants: Vec::new(),
                    warehouse_rows: Vec::new(),
                })
            }
        }

        fn stock_by_vid(
            &self,
            cj_variant_id: &str,
        ) -> impl Future<Output = AppResult<CjVariantStock>> + Send {
            let vid = cj_variant_id.to_string();
            async move {
                Ok(CjVariantStock {
                    cj_variant_id: vid,
                    total: 0,
                    rows: Vec::new(),
                })
            }
        }

        fn stock_by_sku(
            &self,
            _sku: &str,
        ) -> impl Future<Output = AppResult<CjVariantStock>> + Send {
            async move {
                Ok(CjVariantStock {
                    cj_variant_id: String::new(),
                    total: 0,
                    rows: Vec::new(),
                })
            }
        }

        fn freight_calculate(
            &self,
            _start: &str,
            _end: &str,
            _items: &[mapping::CjFreightItem],
            _zip: Option<&str>,
        ) -> impl Future<Output = AppResult<Vec<mapping::CjFreightQuote>>> + Send {
            async move {
                Ok(vec![mapping::CjFreightQuote {
                    logistics_name: "CJPacket Fast Line".to_string(),
                    price_cents: 420,
                    taxes_cents: 35,
                    total_postage_cents: 455,
                    aging: Some("7-12 days".to_string()),
                }])
            }
        }

        fn create_order(
            &self,
            _payload: &Value,
        ) -> impl Future<Output = AppResult<CjCreatedOrder>> + Send {
            self.log("create");
            async move {
                Ok(CjCreatedOrder {
                    cj_order_id: "SD-1".to_string(),
                    order_code: Some("SD-1".to_string()),
                    status: "UNPAID".to_string(),
                    total_cents: Some(2375),
                })
            }
        }

        fn confirm_order(
            &self,
            _cj_order_id: &str,
        ) -> impl Future<Output = AppResult<()>> + Send {
            self.log("confirm");
            async move { Ok(()) }
        }

        fn get_balance(&self) -> impl Future<Output = AppResult<CjBalance>> + Send {
            async move {
                Ok(CjBalance {
                    amount_cents: 15230,
                    no_withdrawal_cents: 1000,
                    freeze_cents: 500,
                })
            }
        }

        fn pay_balance(
            &self,
            _cj_order_id: &str,
        ) -> impl Future<Output = AppResult<()>> + Send {
            self.log("pay");
            let fail = *self.fail_pay.lock().unwrap();
            async move {
                if fail {
                    Err(AppError::BadGateway(
                        "CJ balance payment failed: Insufficient balance".into(),
                    ))
                } else {
                    Ok(())
                }
            }
        }

        fn order_detail(
            &self,
            _cj_order_id: &str,
        ) -> impl Future<Output = AppResult<CjOrderDetailInfo>> + Send {
            self.log("detail");
            let detail = self.detail.lock().unwrap().clone();
            async move { Ok(detail) }
        }

        fn cancel_order(
            &self,
            _cj_order_id: &str,
        ) -> impl Future<Output = AppResult<()>> + Send {
            self.log("cancel");
            async move { Ok(()) }
        }
    }

    // -- Service tests (throwaway MongoDB, skip when absent) ---------

    struct DbFixture {
        db: mongodb::Database,
        client: MockFulfillmentClient,
        order_id: ObjectId,
    }

    async fn db_fixture() -> Option<DbFixture> {
        let uri = std::env::var("TEST_MONGODB_URI").unwrap_or_else(|_| {
            "mongodb://127.0.0.1:27017/?serverSelectionTimeoutMS=500".to_string()
        });
        let client = mongodb::Client::with_uri_str(uri).await.ok()?;
        let db = client.database(&format!(
            "cartznz_cj_fulfillment_test_{}",
            uuid::Uuid::new_v4().simple()
        ));
        crate::database::ping(&db).await.ok()?;

        let product = product_with_variant(true);
        ProductRepository::new(&db)
            .insert(&product)
            .await
            .ok()?;
        let order = order_with_items(vec![item(&product, 2)]);
        let order_id = order.id.unwrap();
        OrderRepository::new(&db).insert(&order).await.ok()?;
        Some(DbFixture {
            db,
            client: MockFulfillmentClient::new(),
            order_id,
        })
    }

    fn create_input() -> CreateCjOrderRequest {
        CreateCjOrderRequest {
            logistics_name: "CJPacket Fast Line".to_string(),
            sandbox: false,
            freight_cents: Some(455),
        }
    }

    #[tokio::test]
    async fn create_stores_the_record_and_duplicate_is_a_conflict() {
        let Some(fx) = db_fixture().await else {
            eprintln!("skipping: no MongoDB available for CJ fulfillment tests");
            return;
        };
        let service = CjFulfillmentService::new(&fx.db, &fx.client);
        let admin = ObjectId::new();
        let raw = fx.order_id.to_hex();

        let view = service.view(&raw).await.unwrap();
        assert!(view.has_cj_items);
        assert!(view.fulfillment.is_none(), "nothing sent yet");
        assert_eq!(view.balance.unwrap().amount_cents, 15230);

        let created = service.create(admin, &raw, create_input()).await.unwrap();
        assert_eq!(created.status, STATUS_CREATED);
        assert_eq!(created.cj_order_id.as_deref(), Some("SD-1"));
        assert_eq!(created.cj_total_cents, Some(2375));
        assert_eq!(created.freight_cents, 455);
        assert_eq!(fx.client.calls(), vec!["create".to_string()]);

        let err = service.create(admin, &raw, create_input()).await.unwrap_err();
        assert!(matches!(err, AppError::Conflict(_)), "got {err:?}");
    }

    #[tokio::test]
    async fn confirm_pay_confirms_before_paying_and_pay_failure_keeps_confirmed() {
        let Some(fx) = db_fixture().await else {
            eprintln!("skipping: no MongoDB available for CJ fulfillment tests");
            return;
        };
        let service = CjFulfillmentService::new(&fx.db, &fx.client);
        let admin = ObjectId::new();
        let raw = fx.order_id.to_hex();
        service.create(admin, &raw, create_input()).await.unwrap();

        // Pay fails (insufficient balance): the record stays
        // confirmed, the error is recorded and returned.
        *fx.client.fail_pay.lock().unwrap() = true;
        let err = service.confirm_pay(admin, &raw).await.unwrap_err();
        assert!(err.to_string().contains("Insufficient balance"), "{err}");
        assert_eq!(
            fx.client.calls(),
            vec!["create".to_string(), "confirm".to_string(), "pay".to_string()],
            "confirm is called before pay"
        );
        let record = service
            .fulfillments
            .find_by_order_id(fx.order_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(record.status, STATUS_CONFIRMED);
        assert!(record.last_error.is_some());

        // Retry after "topping up": pays WITHOUT re-confirming.
        *fx.client.fail_pay.lock().unwrap() = false;
        let paid = service.confirm_pay(admin, &raw).await.unwrap();
        assert_eq!(paid.status, STATUS_PAID);
        assert!(paid.last_error.is_none());
        assert_eq!(
            fx.client.calls(),
            vec![
                "create".to_string(),
                "confirm".to_string(),
                "pay".to_string(),
                "pay".to_string(),
            ]
        );

        // Paying again is a conflict.
        let err = service.confirm_pay(admin, &raw).await.unwrap_err();
        assert!(matches!(err, AppError::Conflict(_)), "got {err:?}");
    }

    #[tokio::test]
    async fn sync_maps_status_and_copies_tracking_to_the_local_order() {
        let Some(fx) = db_fixture().await else {
            eprintln!("skipping: no MongoDB available for CJ fulfillment tests");
            return;
        };
        let service = CjFulfillmentService::new(&fx.db, &fx.client);
        let admin = ObjectId::new();
        let raw = fx.order_id.to_hex();
        service.create(admin, &raw, create_input()).await.unwrap();
        service.confirm_pay(admin, &raw).await.unwrap();

        {
            let mut detail = fx.client.detail.lock().unwrap();
            detail.raw_status = "SHIPPED".to_string();
            detail.tracking_number = Some("YT24106000001".to_string());
        }
        let synced = service.sync(admin, &raw).await.unwrap();
        assert_eq!(synced.status, STATUS_SHIPPED);
        assert_eq!(synced.tracking_number.as_deref(), Some("YT24106000001"));
        assert!(synced.last_synced_at.is_some());

        let order = OrderRepository::new(&fx.db)
            .find_by_id(fx.order_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            order.shipping.tracking_number.as_deref(),
            Some("YT24106000001"),
            "tracking lands on the local order's shipping, like the admin UI edits"
        );
        assert_eq!(order.shipping.provider.as_deref(), Some("CJPacket Fast Line"));
        assert_eq!(order.order_status, "confirmed", "sync never moves the local order status");
        assert!(order
            .status_history
            .iter()
            .any(|entry| entry.note.contains("YT24106000001")));
    }

    #[tokio::test]
    async fn cancel_only_works_from_created() {
        let Some(fx) = db_fixture().await else {
            eprintln!("skipping: no MongoDB available for CJ fulfillment tests");
            return;
        };
        let service = CjFulfillmentService::new(&fx.db, &fx.client);
        let admin = ObjectId::new();
        let raw = fx.order_id.to_hex();
        service.create(admin, &raw, create_input()).await.unwrap();

        let cancelled = service.cancel(admin, &raw).await.unwrap();
        assert_eq!(cancelled.status, STATUS_CANCELLED);
        assert!(fx.client.calls().contains(&"cancel".to_string()));

        // A cancelled fulfillment can be created again…
        let recreated = service.create(admin, &raw, create_input()).await.unwrap();
        assert_eq!(recreated.status, STATUS_CREATED);

        // …but once paid, cancel is refused before any CJ call.
        service.confirm_pay(admin, &raw).await.unwrap();
        let calls_before = fx.client.calls().len();
        let err = service.cancel(admin, &raw).await.unwrap_err();
        assert!(matches!(err, AppError::Validation(_)), "got {err:?}");
        assert_eq!(fx.client.calls().len(), calls_before, "no CJ call was made");
    }
}
