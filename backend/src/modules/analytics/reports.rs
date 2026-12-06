//! Phase 6 analytics reports (PRD section 6.9) — pure aggregation
//! functions over fetched documents, in the same style as the Phase 5
//! overview (`service::compute_overview`). The service layer fetches
//! documents; everything here is deterministic and unit-tested with
//! fixtures, because this VM has no MongoDB to run live queries
//! against.
//!
//! Shared money definitions — deliberately identical to Phase 5:
//!   * **Net revenue** = Σ over payments whose status is `paid`,
//!     `partially_refunded`, or `refunded` of (amount − refundedAmount).
//!   * **Paid orders** = orders with paymentStatus `paid` or
//!     `partially_refunded`. Fully refunded orders carry
//!     paymentStatus `refunded` and are excluded from unit/revenue
//!     counts everywhere in these reports.
//!
//! Report-specific rules are documented on each function.

use std::collections::{HashMap, HashSet};

use chrono::{Datelike, Duration, NaiveDate};
use mongodb::bson::oid::ObjectId;

use crate::{
    common::errors::{AppError, AppResult},
    modules::{
        cart::model::Cart,
        coupons::model::{Coupon, CouponRedemption},
        orders::model::{Order, PAYMENT_PAID, PAYMENT_PARTIALLY_REFUNDED},
        payments::model::{Payment, STATUS_PAID, STATUS_PARTIALLY_REFUNDED, STATUS_REFUNDED},
        products::model::{Product, STATUS_ACTIVE, STATUS_ARCHIVED},
        users::model::{User, ROLE_CUSTOMER},
    },
};

use super::dto::{
    CartsReport, CouponPerformance, CouponsReport, CustomersReport, DeadStockEntry,
    InventoryReport, ProductPerformance, SalesBucket, SalesReport, SalesTotals, TopCustomer,
};

// --- Shared predicates (single source of truth for Phase 5 + 6) ------

pub(crate) fn is_revenue_payment(payment: &Payment) -> bool {
    matches!(
        payment.status.as_str(),
        STATUS_PAID | STATUS_PARTIALLY_REFUNDED | STATUS_REFUNDED
    )
}

/// What the store kept from a payment, in cents.
pub(crate) fn payment_net(payment: &Payment) -> i64 {
    payment.amount - payment.refunded_amount
}

pub(crate) fn is_paid_order(order: &Order) -> bool {
    order.payment_status == PAYMENT_PAID || order.payment_status == PAYMENT_PARTIALLY_REFUNDED
}

pub(crate) fn date_of(dt: mongodb::bson::DateTime) -> NaiveDate {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|d| d.date_naive())
        .unwrap_or_default()
}

fn rfc3339(dt: mongodb::bson::DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

fn round2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

// --- Range handling ---------------------------------------------------

/// Maximum report span, in days (a leap year of daily buckets).
pub const MAX_RANGE_DAYS: i64 = 366;

/// Resolve the `from`/`to` query params into an inclusive UTC date
/// range. Defaults: `to` = today, `from` = `to` − 29 days (a 30-day
/// window, matching the overview default).
pub fn resolve_range(
    from: Option<&str>,
    to: Option<&str>,
    today: NaiveDate,
) -> AppResult<(NaiveDate, NaiveDate)> {
    let parse = |raw: &str, field: &str| -> AppResult<NaiveDate> {
        NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d")
            .map_err(|_| AppError::Validation(format!("{field} must be a YYYY-MM-DD date")))
    };
    let to = match to {
        Some(raw) => parse(raw, "to")?,
        None => today,
    };
    let from = match from {
        Some(raw) => parse(raw, "from")?,
        None => to - Duration::days(29),
    };
    if from > to {
        return Err(AppError::Validation(
            "from must be on or before to".to_string(),
        ));
    }
    if (to - from).num_days() + 1 > MAX_RANGE_DAYS {
        return Err(AppError::Validation(format!(
            "date range must not exceed {MAX_RANGE_DAYS} days"
        )));
    }
    Ok((from, to))
}

fn in_range(date: NaiveDate, from: NaiveDate, to: NaiveDate) -> bool {
    date >= from && date <= to
}

// --- Sales time series -------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Granularity {
    Day,
    Week,
    Month,
}

impl Granularity {
    pub fn parse(raw: Option<&str>) -> AppResult<Self> {
        match raw.unwrap_or("day") {
            "day" => Ok(Self::Day),
            "week" => Ok(Self::Week),
            "month" => Ok(Self::Month),
            other => Err(AppError::Validation(format!(
                "granularity must be day, week or month, got '{other}'"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Day => "day",
            Self::Week => "week",
            Self::Month => "month",
        }
    }

    /// The first day of the bucket containing `date` (the date itself
    /// for days, the ISO Monday for weeks, the 1st for months).
    pub fn bucket_start(&self, date: NaiveDate) -> NaiveDate {
        match self {
            Self::Day => date,
            Self::Week => date - Duration::days(date.weekday().num_days_from_monday() as i64),
            Self::Month => date.with_day(1).unwrap_or(date),
        }
    }

    fn next_bucket(&self, start: NaiveDate) -> NaiveDate {
        match self {
            Self::Day => start + Duration::days(1),
            Self::Week => start + Duration::days(7),
            Self::Month => start
                .checked_add_months(chrono::Months::new(1))
                .unwrap_or(start),
        }
    }
}

/// Sales time series over [from, to].
///
/// Money is attributed by **payment creation date** (the same rule as
/// the Phase 5 revenue series, so the two agree): a bucket's gross
/// sales are the amounts of revenue-status payments created in it,
/// refunds are those payments' refunded amounts, and net revenue is
/// the shared definition. Orders/units are attributed by **order
/// creation date** over paid orders. Buckets are zero-filled across
/// the whole range.
pub fn compute_sales(
    orders: &[Order],
    payments: &[Payment],
    from: NaiveDate,
    to: NaiveDate,
    granularity: Granularity,
) -> SalesReport {
    #[derive(Default, Clone, Copy)]
    struct Acc {
        gross: i64,
        refunds: i64,
        orders: u64,
        units: i64,
    }

    let mut by_bucket: HashMap<NaiveDate, Acc> = HashMap::new();
    for payment in payments.iter().filter(|p| is_revenue_payment(p)) {
        let date = date_of(payment.created_at);
        if !in_range(date, from, to) {
            continue;
        }
        let entry = by_bucket.entry(granularity.bucket_start(date)).or_default();
        entry.gross += payment.amount;
        entry.refunds += payment.refunded_amount;
    }
    for order in orders.iter().filter(|o| is_paid_order(o)) {
        let date = date_of(order.created_at);
        if !in_range(date, from, to) {
            continue;
        }
        let entry = by_bucket.entry(granularity.bucket_start(date)).or_default();
        entry.orders += 1;
        entry.units += order.items.iter().map(|i| i.quantity).sum::<i64>();
    }

    let mut buckets = Vec::new();
    let mut cursor = granularity.bucket_start(from);
    let last = granularity.bucket_start(to);
    while cursor <= last {
        let acc = by_bucket.get(&cursor).copied().unwrap_or_default();
        let net = acc.gross - acc.refunds;
        buckets.push(SalesBucket {
            period_start: cursor.format("%Y-%m-%d").to_string(),
            gross_sales: acc.gross,
            refunds: acc.refunds,
            net_revenue: net,
            orders: acc.orders,
            units_sold: acc.units,
            average_order_value: if acc.orders == 0 {
                0
            } else {
                (net as f64 / acc.orders as f64).round() as i64
            },
        });
        cursor = granularity.next_bucket(cursor);
    }

    let totals_acc = buckets.iter().fold(Acc::default(), |mut acc, b| {
        acc.gross += b.gross_sales;
        acc.refunds += b.refunds;
        acc.orders += b.orders;
        acc.units += b.units_sold;
        acc
    });
    let total_net = totals_acc.gross - totals_acc.refunds;
    SalesReport {
        from: from.format("%Y-%m-%d").to_string(),
        to: to.format("%Y-%m-%d").to_string(),
        granularity: granularity.as_str().to_string(),
        totals: SalesTotals {
            gross_sales: totals_acc.gross,
            refunds: totals_acc.refunds,
            net_revenue: total_net,
            orders: totals_acc.orders,
            units_sold: totals_acc.units,
            average_order_value: if totals_acc.orders == 0 {
                0
            } else {
                (total_net as f64 / totals_acc.orders as f64).round() as i64
            },
        },
        buckets,
    }
}

// --- Product performance ------------------------------------------------

/// Available stock (quantity − reserved) summed over a product's
/// tracked inventory rows (the product itself, or its variants).
/// `None` when the product tracks no inventory at all.
pub fn product_available_stock(product: &Product) -> Option<i64> {
    if product.has_variants {
        let mut total = 0i64;
        let mut any_tracked = false;
        for variant in &product.variants {
            if variant.inventory.track_inventory {
                any_tracked = true;
                total += variant.inventory.quantity - variant.inventory.reserved;
            }
        }
        any_tracked.then_some(total)
    } else if product.inventory.track_inventory {
        Some(product.inventory.quantity - product.inventory.reserved)
    } else {
        None
    }
}

/// Per-product performance over paid orders created in [from, to].
/// Only products with at least one unit sold in the range appear.
/// Revenue is gross item revenue (Σ line totals): order-level refunds
/// are not allocated to products, because a partial refund cannot be
/// attributed to a specific line — the sales report is the net-revenue
/// source of truth.
pub fn compute_products(
    orders: &[Order],
    products: &[Product],
    from: NaiveDate,
    to: NaiveDate,
    limit: usize,
) -> Vec<ProductPerformance> {
    let products_by_id: HashMap<ObjectId, &Product> =
        products.iter().filter_map(|p| p.id.map(|id| (id, p))).collect();

    struct Acc {
        units: i64,
        revenue: i64,
        order_ids: HashSet<ObjectId>,
    }
    let mut by_product: HashMap<ObjectId, Acc> = HashMap::new();
    for order in orders.iter().filter(|o| is_paid_order(o)) {
        if !in_range(date_of(order.created_at), from, to) {
            continue;
        }
        for item in &order.items {
            let entry = by_product.entry(item.product_id).or_insert_with(|| Acc {
                units: 0,
                revenue: 0,
                order_ids: HashSet::new(),
            });
            entry.units += item.quantity;
            entry.revenue += item.line_total;
            if let Some(id) = order.id {
                entry.order_ids.insert(id);
            }
        }
    }

    let mut items: Vec<ProductPerformance> = by_product
        .into_iter()
        .map(|(product_id, acc)| {
            let product = products_by_id.get(&product_id);
            let current_stock = product.and_then(|p| product_available_stock(p));
            let sell_through_percent = match current_stock {
                Some(stock) if acc.units + stock > 0 => {
                    Some(round2(acc.units as f64 / (acc.units + stock) as f64 * 100.0))
                }
                _ => None,
            };
            ProductPerformance {
                product_id: product_id.to_hex(),
                name: product
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| "Deleted product".to_string()),
                sku: product.map(|p| p.sku.clone()).unwrap_or_default(),
                image: product
                    .and_then(|p| p.images.iter().find(|i| i.is_primary).or(p.images.first()))
                    .map(|i| i.url.clone()),
                status: product
                    .map(|p| p.status.clone())
                    .unwrap_or_else(|| "deleted".to_string()),
                units_sold: acc.units,
                revenue: acc.revenue,
                orders: acc.order_ids.len() as u64,
                current_stock,
                sell_through_percent,
            }
        })
        .collect();
    items.sort_by(|a, b| {
        b.revenue
            .cmp(&a.revenue)
            .then_with(|| b.units_sold.cmp(&a.units_sold))
            .then_with(|| a.name.cmp(&b.name))
    });
    items.truncate(limit);
    items
}

// --- Customer analytics --------------------------------------------------

/// Customer analytics. "Paid order" is the shared definition
/// (paid / partially_refunded). New vs returning is defined on
/// **buyers**: an active customer (paid order inside the range) is
/// *returning* when their first-ever paid order predates the range,
/// and a *new buyer* when it falls inside the range. Repeat-purchase
/// rate and average orders per customer are all-time figures over
/// customers with at least one paid order.
pub fn compute_customers(
    users: &[User],
    orders: &[Order],
    from: NaiveDate,
    to: NaiveDate,
) -> CustomersReport {
    let customers: Vec<&User> = users.iter().filter(|u| u.role == ROLE_CUSTOMER).collect();
    let new_customers = customers
        .iter()
        .filter(|u| in_range(date_of(u.created_at), from, to))
        .count() as u64;

    let paid: Vec<&Order> = orders.iter().filter(|o| is_paid_order(o)).collect();

    // First paid order date per user + in-range activity.
    let mut first_paid: HashMap<ObjectId, NaiveDate> = HashMap::new();
    let mut active_in_range: HashSet<ObjectId> = HashSet::new();
    for order in &paid {
        let date = date_of(order.created_at);
        first_paid
            .entry(order.user_id)
            .and_modify(|d| *d = (*d).min(date))
            .or_insert(date);
        if in_range(date, from, to) {
            active_in_range.insert(order.user_id);
        }
    }
    let returning_customers = active_in_range
        .iter()
        .filter(|id| first_paid.get(id).is_some_and(|d| *d < from))
        .count() as u64;
    let active_customers = active_in_range.len() as u64;
    let new_buyers = active_customers - returning_customers;

    // All-time repeat behaviour + top customers.
    let mut per_user: HashMap<ObjectId, (u64, i64, mongodb::bson::DateTime)> = HashMap::new();
    for order in &paid {
        let entry = per_user
            .entry(order.user_id)
            .or_insert((0, 0, order.created_at));
        entry.0 += 1;
        entry.1 += order.pricing.total;
        if order.created_at.timestamp_millis() > entry.2.timestamp_millis() {
            entry.2 = order.created_at;
        }
    }
    let buyers = per_user.len() as u64;
    let repeat_buyers = per_user.values().filter(|(count, _, _)| *count >= 2).count() as u64;
    let repeat_purchase_rate = if buyers == 0 {
        0.0
    } else {
        round2(repeat_buyers as f64 / buyers as f64 * 100.0)
    };
    let average_orders_per_customer = if buyers == 0 {
        0.0
    } else {
        round2(paid.len() as f64 / buyers as f64)
    };

    let users_by_id: HashMap<ObjectId, &User> =
        users.iter().filter_map(|u| u.id.map(|id| (id, u))).collect();
    let mut top_customers: Vec<TopCustomer> = per_user
        .iter()
        .filter_map(|(user_id, (count, spent, last))| {
            let user = users_by_id.get(user_id)?;
            Some(TopCustomer {
                user_id: user_id.to_hex(),
                name: user.name.clone(),
                email: user.email.clone(),
                orders: *count,
                total_spent: *spent,
                last_order_at: rfc3339(*last),
            })
        })
        .collect();
    top_customers.sort_by(|a, b| {
        b.total_spent
            .cmp(&a.total_spent)
            .then_with(|| b.orders.cmp(&a.orders))
            .then_with(|| a.email.cmp(&b.email))
    });
    top_customers.truncate(10);

    CustomersReport {
        from: from.format("%Y-%m-%d").to_string(),
        to: to.format("%Y-%m-%d").to_string(),
        total_customers: customers.len() as u64,
        new_customers,
        active_customers,
        new_buyers,
        returning_customers,
        repeat_purchase_rate,
        average_orders_per_customer,
        top_customers,
    }
}

// --- Inventory health -----------------------------------------------------

/// Inventory health over non-archived products.
///
/// Products have **no cost field**, so stock value is computed at
/// selling price and labelled retail value — a cost valuation is
/// never invented. "Units" are *available* units (quantity −
/// reserved) over tracked inventory rows; untracked rows count as
/// SKUs but contribute no units. Dead stock = active products with
/// available stock whose last paid sale is older than the window
/// (or that have never sold).
pub fn compute_inventory(
    products: &[Product],
    orders: &[Order],
    today: NaiveDate,
    dead_stock_days: i64,
) -> InventoryReport {
    let dead_stock_days = dead_stock_days.clamp(1, 365);
    let mut total_skus = 0u64;
    let mut total_units = 0i64;
    let mut reserved_units = 0i64;
    let mut retail_value = 0i64;
    let mut low_stock_count = 0usize;
    let mut out_of_stock_count = 0usize;

    // Per-product available stock + retail value (tracked rows only).
    let mut per_product: HashMap<ObjectId, (i64, i64)> = HashMap::new();
    for product in products.iter().filter(|p| p.status != STATUS_ARCHIVED) {
        let rows: Vec<(i64, &crate::modules::products::model::Inventory)> =
            if product.has_variants {
                product
                    .variants
                    .iter()
                    .map(|v| (v.price, &v.inventory))
                    .collect()
            } else {
                vec![(product.price, &product.inventory)]
            };
        total_skus += rows.len() as u64;
        let mut product_available = 0i64;
        let mut product_value = 0i64;
        for (price, inv) in rows {
            if !inv.track_inventory {
                continue;
            }
            let available = inv.quantity - inv.reserved;
            total_units += available;
            reserved_units += inv.reserved;
            retail_value += available * price;
            product_available += available;
            product_value += available * price;
            if available <= 0 {
                out_of_stock_count += 1;
            } else if available <= inv.low_stock_threshold {
                low_stock_count += 1;
            }
        }
        if let Some(id) = product.id {
            per_product.insert(id, (product_available, product_value));
        }
    }

    // Last paid sale per product (all time).
    let mut last_sale: HashMap<ObjectId, NaiveDate> = HashMap::new();
    for order in orders.iter().filter(|o| is_paid_order(o)) {
        let date = date_of(order.created_at);
        for item in &order.items {
            last_sale
                .entry(item.product_id)
                .and_modify(|d| *d = (*d).max(date))
                .or_insert(date);
        }
    }
    let cutoff = today - Duration::days(dead_stock_days);
    let mut dead_stock: Vec<DeadStockEntry> = products
        .iter()
        .filter(|p| p.status == STATUS_ACTIVE)
        .filter_map(|p| {
            let id = p.id?;
            let (available, value) = per_product.get(&id).copied().unwrap_or((0, 0));
            if available <= 0 {
                return None;
            }
            let last = last_sale.get(&id).copied();
            if last.is_some_and(|d| d >= cutoff) {
                return None;
            }
            Some(DeadStockEntry {
                product_id: id.to_hex(),
                name: p.name.clone(),
                sku: p.sku.clone(),
                stock: available,
                retail_value: value,
                last_sale_at: last.map(|d| d.format("%Y-%m-%d").to_string()),
            })
        })
        .collect();
    dead_stock.sort_by(|a, b| {
        b.retail_value
            .cmp(&a.retail_value)
            .then_with(|| a.name.cmp(&b.name))
    });

    InventoryReport {
        total_skus,
        total_units,
        reserved_units,
        retail_value,
        retail_value_basis: "Retail value at selling price (products have no cost field)"
            .to_string(),
        low_stock_count,
        out_of_stock_count,
        dead_stock_days,
        dead_stock,
    }
}

// --- Coupon analytics ------------------------------------------------------

/// Coupon performance over redemptions recorded in [from, to]. Every
/// coupon appears (zero rows included) so inactive/unused coupons are
/// visible. Revenue is the full total of the orders that redeemed
/// the coupon in the range — not incremental revenue.
pub fn compute_coupons(
    coupons: &[Coupon],
    redemptions: &[CouponRedemption],
    orders: &[Order],
    from: NaiveDate,
    to: NaiveDate,
) -> CouponsReport {
    let order_totals: HashMap<ObjectId, i64> = orders
        .iter()
        .filter_map(|o| o.id.map(|id| (id, o.pricing.total)))
        .collect();

    struct Acc {
        count: u64,
        discount: i64,
        revenue: i64,
    }
    let mut by_coupon: HashMap<ObjectId, Acc> = HashMap::new();
    for redemption in redemptions {
        if !in_range(date_of(redemption.created_at), from, to) {
            continue;
        }
        let entry = by_coupon.entry(redemption.coupon_id).or_insert(Acc {
            count: 0,
            discount: 0,
            revenue: 0,
        });
        entry.count += 1;
        entry.discount += redemption.discount_amount;
        entry.revenue += order_totals.get(&redemption.order_id).copied().unwrap_or(0);
    }

    let mut items: Vec<CouponPerformance> = coupons
        .iter()
        .map(|coupon| {
            let acc = coupon.id.and_then(|id| by_coupon.get(&id));
            CouponPerformance {
                coupon_id: coupon.id.map(|id| id.to_hex()).unwrap_or_default(),
                code: coupon.code.clone(),
                is_active: coupon.is_active,
                redemptions: acc.map(|a| a.count).unwrap_or(0),
                discount_given: acc.map(|a| a.discount).unwrap_or(0),
                revenue: acc.map(|a| a.revenue).unwrap_or(0),
            }
        })
        .collect();
    items.sort_by(|a, b| {
        b.redemptions
            .cmp(&a.redemptions)
            .then_with(|| b.discount_given.cmp(&a.discount_given))
            .then_with(|| a.code.cmp(&b.code))
    });

    CouponsReport {
        from: from.format("%Y-%m-%d").to_string(),
        to: to.format("%Y-%m-%d").to_string(),
        total_redemptions: items.iter().map(|i| i.redemptions).sum(),
        total_discount_given: items.iter().map(|i| i.discount_given).sum(),
        total_revenue: items.iter().map(|i| i.revenue).sum(),
        items,
    }
}

// --- Cart insights -----------------------------------------------------------

pub const ABANDONED_AFTER_HOURS: i64 = 24;

/// Cart insights from server cart documents. A cart is *abandoned*
/// when it still holds items and has not been updated for over 24
/// hours: a completed checkout clears the cart, so items still
/// present were never purchased.
pub fn compute_carts(carts: &[Cart], now: chrono::DateTime<chrono::Utc>) -> CartsReport {
    let threshold_millis = now.timestamp_millis() - ABANDONED_AFTER_HOURS * 3_600_000;
    let mut carts_with_items = 0u64;
    let mut active_carts = 0u64;
    let mut abandoned_carts = 0u64;
    let mut items_in_abandoned = 0i64;
    for cart in carts {
        if cart.items.is_empty() {
            continue;
        }
        carts_with_items += 1;
        if cart.updated_at.timestamp_millis() <= threshold_millis {
            abandoned_carts += 1;
            items_in_abandoned += cart.items.iter().map(|i| i.quantity).sum::<i64>();
        } else {
            active_carts += 1;
        }
    }
    CartsReport {
        total_carts: carts.len() as u64,
        carts_with_items,
        active_carts,
        abandoned_carts,
        abandoned_after_hours: ABANDONED_AFTER_HOURS,
        items_in_abandoned_carts: items_in_abandoned,
        definition: "A cart with items not updated for over 24 hours is abandoned; \
                     checkout clears the cart, so remaining items were not purchased."
            .to_string(),
    }
}

// --- CSV export ---------------------------------------------------------------

/// RFC 4180 field escaping: quote when the field contains a comma,
/// quote, or line break; double embedded quotes.
pub fn csv_escape(field: &str) -> String {
    if field.contains(',') || field.contains('"') || field.contains('\n') || field.contains('\r')
    {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}

pub fn csv_document(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    let header_line: Vec<String> = header.iter().map(|h| csv_escape(h)).collect();
    out.push_str(&header_line.join(","));
    out.push_str("\r\n");
    for row in rows {
        let line: Vec<String> = row.iter().map(|f| csv_escape(f)).collect();
        out.push_str(&line.join(","));
        out.push_str("\r\n");
    }
    out
}

pub fn sales_csv(report: &SalesReport) -> String {
    let rows: Vec<Vec<String>> = report
        .buckets
        .iter()
        .map(|b| {
            vec![
                b.period_start.clone(),
                b.gross_sales.to_string(),
                b.refunds.to_string(),
                b.net_revenue.to_string(),
                b.orders.to_string(),
                b.units_sold.to_string(),
                b.average_order_value.to_string(),
            ]
        })
        .collect();
    csv_document(
        &[
            "period_start",
            "gross_sales_cents",
            "refunds_cents",
            "net_revenue_cents",
            "orders",
            "units_sold",
            "average_order_value_cents",
        ],
        &rows,
    )
}

pub fn products_csv(items: &[ProductPerformance]) -> String {
    let rows: Vec<Vec<String>> = items
        .iter()
        .map(|p| {
            vec![
                p.product_id.clone(),
                p.name.clone(),
                p.sku.clone(),
                p.units_sold.to_string(),
                p.revenue.to_string(),
                p.current_stock.map(|s| s.to_string()).unwrap_or_default(),
                p.sell_through_percent
                    .map(|v| format!("{v:.2}"))
                    .unwrap_or_default(),
            ]
        })
        .collect();
    csv_document(
        &[
            "product_id",
            "name",
            "sku",
            "units_sold",
            "revenue_cents",
            "current_stock",
            "sell_through_percent",
        ],
        &rows,
    )
}

/// One row of the customers CSV export: a customer with at least one
/// paid order, all-time figures, biggest spender first.
pub struct CustomerExportRow {
    pub user_id: String,
    pub name: String,
    pub email: String,
    pub orders: u64,
    pub total_spent: i64,
    pub first_order_at: String,
    pub last_order_at: String,
}

pub fn compute_customer_export(users: &[User], orders: &[Order]) -> Vec<CustomerExportRow> {
    let users_by_id: HashMap<ObjectId, &User> =
        users.iter().filter_map(|u| u.id.map(|id| (id, u))).collect();
    let mut per_user: HashMap<
        ObjectId,
        (u64, i64, mongodb::bson::DateTime, mongodb::bson::DateTime),
    > = HashMap::new();
    for order in orders.iter().filter(|o| is_paid_order(o)) {
        let entry = per_user
            .entry(order.user_id)
            .or_insert((0, 0, order.created_at, order.created_at));
        entry.0 += 1;
        entry.1 += order.pricing.total;
        if order.created_at.timestamp_millis() < entry.2.timestamp_millis() {
            entry.2 = order.created_at;
        }
        if order.created_at.timestamp_millis() > entry.3.timestamp_millis() {
            entry.3 = order.created_at;
        }
    }
    let mut rows: Vec<CustomerExportRow> = per_user
        .iter()
        .filter_map(|(user_id, (count, spent, first, last))| {
            let user = users_by_id.get(user_id)?;
            Some(CustomerExportRow {
                user_id: user_id.to_hex(),
                name: user.name.clone(),
                email: user.email.clone(),
                orders: *count,
                total_spent: *spent,
                first_order_at: rfc3339(*first),
                last_order_at: rfc3339(*last),
            })
        })
        .collect();
    rows.sort_by(|a, b| {
        b.total_spent
            .cmp(&a.total_spent)
            .then_with(|| a.email.cmp(&b.email))
    });
    rows
}

pub fn customers_csv(rows: &[CustomerExportRow]) -> String {
    let csv_rows: Vec<Vec<String>> = rows
        .iter()
        .map(|r| {
            vec![
                r.user_id.clone(),
                r.name.clone(),
                r.email.clone(),
                r.orders.to_string(),
                r.total_spent.to_string(),
                r.first_order_at.clone(),
                r.last_order_at.clone(),
            ]
        })
        .collect();
    csv_document(
        &[
            "customer_id",
            "name",
            "email",
            "orders",
            "total_spent_cents",
            "first_order_at",
            "last_order_at",
        ],
        &csv_rows,
    )
}

/// Orders CSV: every order created in the range (any status), oldest
/// first, with the customer's account email resolved from users.
pub fn orders_csv(orders: &[Order], users: &[User], from: NaiveDate, to: NaiveDate) -> String {
    let users_by_id: HashMap<ObjectId, &User> =
        users.iter().filter_map(|u| u.id.map(|id| (id, u))).collect();
    let mut in_range_orders: Vec<&Order> = orders
        .iter()
        .filter(|o| in_range(date_of(o.created_at), from, to))
        .collect();
    in_range_orders.sort_by_key(|o| o.created_at.timestamp_millis());
    let rows: Vec<Vec<String>> = in_range_orders
        .iter()
        .map(|o| {
            vec![
                o.order_number.clone(),
                rfc3339(o.created_at),
                users_by_id
                    .get(&o.user_id)
                    .map(|u| u.email.clone())
                    .unwrap_or_default(),
                o.order_status.clone(),
                o.payment_status.clone(),
                o.pricing.total.to_string(),
            ]
        })
        .collect();
    csv_document(
        &[
            "order_number",
            "created_at",
            "customer_email",
            "order_status",
            "payment_status",
            "total_cents",
        ],
        &rows,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::{
        addresses::model::ShippingAddress,
        cart::model::CartItem,
        orders::{
            model::{OrderItem, ORDER_CANCELLED, ORDER_DELIVERED, ORDER_PENDING, PAYMENT_FAILED, PAYMENT_PENDING, PAYMENT_REFUNDED},
            pricing::Pricing,
        },
        products::model::{Inventory, ProductImage},
    };

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn millis(d: NaiveDate) -> i64 {
        d.and_hms_opt(12, 0, 0).unwrap().and_utc().timestamp_millis()
    }

    fn bson(d: NaiveDate) -> mongodb::bson::DateTime {
        mongodb::bson::DateTime::from_millis(millis(d))
    }

    fn order(
        user: ObjectId,
        payment_status: &str,
        items: Vec<(ObjectId, i64, i64)>, // (product, unit_price, qty)
        created: NaiveDate,
    ) -> Order {
        let subtotal: i64 = items.iter().map(|(_, p, q)| p * q).sum();
        Order {
            id: Some(ObjectId::new()),
            order_number: "CZ-TEST-000001".to_string(),
            user_id: user,
            items: items
                .iter()
                .map(|(pid, price, qty)| OrderItem {
                    product_id: *pid,
                    variant_id: None,
                    name: "Widget".to_string(),
                    sku: "W-1".to_string(),
                    image: None,
                    variant_name: None,
                    unit_price: *price,
                    quantity: *qty,
                    line_total: price * qty,
                    track_inventory: true,
                })
                .collect(),
            pricing: Pricing {
                subtotal,
                discount: 0,
                shipping_cost: 0,
                tax: 0,
                total: subtotal,
                currency: "USD".to_string(),
            },
            coupon: None,
            shipping_address: ShippingAddress {
                full_name: "Test Buyer".to_string(),
                phone: "123".to_string(),
                address_line1: "1 Main St".to_string(),
                address_line2: None,
                city: "Springfield".to_string(),
                state: "IL".to_string(),
                postal_code: "62701".to_string(),
                country: "US".to_string(),
            },
            payment_method: "stripe_card".to_string(),
            payment_status: payment_status.to_string(),
            order_status: ORDER_DELIVERED.to_string(),
            shipping: Default::default(),
            customer_note: None,
            admin_note: None,
            idempotency_key: "k".to_string(),
            status_history: Vec::new(),
            created_at: bson(created),
            updated_at: bson(created),
        }
    }

    fn payment(amount: i64, refunded: i64, status: &str, created: NaiveDate) -> Payment {
        Payment {
            id: Some(ObjectId::new()),
            order_id: ObjectId::new(),
            user_id: ObjectId::new(),
            payment_method: "stripe_card".to_string(),
            provider: "stripe".to_string(),
            provider_transaction_id: Some("pi_test".to_string()),
            amount,
            refunded_amount: refunded,
            refund_ids: Vec::new(),
            currency: "USD".to_string(),
            status: status.to_string(),
            paid_at: None,
            created_at: bson(created),
            updated_at: bson(created),
        }
    }

    fn product(name: &str, price: i64, quantity: i64, threshold: i64, status: &str) -> Product {
        Product {
            id: Some(ObjectId::new()),
            name: name.to_string(),
            slug: name.to_lowercase().replace(' ', "-"),
            description: String::new(),
            short_description: String::new(),
            category_id: ObjectId::new(),
            sku: format!("SKU-{name}"),
            images: vec![ProductImage {
                url: "https://img.test/x.png".to_string(),
                alt: String::new(),
                is_primary: true,
                sort_order: 0,
            }],
            price,
            compare_at_price: None,
            currency: "USD".to_string(),
            has_variants: false,
            variants: Vec::new(),
            inventory: Inventory {
                quantity,
                reserved: 0,
                track_inventory: true,
                low_stock_threshold: threshold,
            },
            attributes: Default::default(),
            tags: Vec::new(),
            status: status.to_string(),
            is_featured: false,
            seo: Default::default(),
            rating: Default::default(),
            in_stock: quantity > 0,
            cj_product_id: None,
            cj_cost_cents: None,
            cj_last_synced_at: None,
            cj_auto_price: true,
            created_at: bson(date(2026, 1, 1)),
            updated_at: bson(date(2026, 1, 1)),
        }
    }

    fn user(name: &str, created: NaiveDate) -> User {
        let mut u = User::new_customer(
            name.to_string(),
            format!("{}@test.dev", name.to_lowercase().replace(' ', ".")),
            None,
            "hash".to_string(),
        );
        u.id = Some(ObjectId::new());
        u.created_at = bson(created);
        u.updated_at = bson(created);
        u
    }

    #[test]
    fn range_defaults_and_validation() {
        let today = date(2026, 12, 4);
        let (from, to) = resolve_range(None, None, today).unwrap();
        assert_eq!(to, today);
        assert_eq!(from, date(2026, 11, 5)); // 30-day inclusive window
        assert!(resolve_range(Some("2026-12-05"), Some("2026-12-04"), today).is_err());
        assert!(resolve_range(Some("not-a-date"), None, today).is_err());
        assert!(resolve_range(Some("2025-01-01"), Some("2026-12-31"), today).is_err());
        let (from, to) = resolve_range(Some("2026-01-01"), Some("2026-01-31"), today).unwrap();
        assert_eq!((from, to), (date(2026, 1, 1), date(2026, 1, 31)));
    }

    #[test]
    fn granularity_parsing_and_buckets() {
        assert_eq!(Granularity::parse(None).unwrap(), Granularity::Day);
        assert_eq!(Granularity::parse(Some("week")).unwrap(), Granularity::Week);
        assert!(Granularity::parse(Some("year")).is_err());
        // 2026-12-04 is a Friday; its ISO week starts Monday 2026-11-30.
        assert_eq!(
            Granularity::Week.bucket_start(date(2026, 12, 4)),
            date(2026, 11, 30)
        );
        assert_eq!(
            Granularity::Month.bucket_start(date(2026, 12, 4)),
            date(2026, 12, 1)
        );
    }

    #[test]
    fn sales_daily_buckets_net_refunds_and_zero_fill() {
        let from = date(2026, 12, 2);
        let to = date(2026, 12, 4);
        let buyer = ObjectId::new();
        let pid = ObjectId::new();
        let orders = vec![
            order(buyer, PAYMENT_PAID, vec![(pid, 1_000, 2)], date(2026, 12, 2)),
            order(buyer, PAYMENT_PENDING, vec![(pid, 500, 1)], date(2026, 12, 3)),
            order(buyer, PAYMENT_PAID, vec![(pid, 2_000, 1)], date(2026, 11, 1)), // outside
        ];
        let payments = vec![
            payment(2_000, 500, STATUS_PARTIALLY_REFUNDED, date(2026, 12, 2)),
            payment(9_999, 0, "pending", date(2026, 12, 3)),
            payment(3_000, 3_000, STATUS_REFUNDED, date(2026, 12, 4)),
        ];
        let report = compute_sales(&orders, &payments, from, to, Granularity::Day);
        assert_eq!(report.buckets.len(), 3);
        assert_eq!(report.buckets[0].gross_sales, 2_000);
        assert_eq!(report.buckets[0].refunds, 500);
        assert_eq!(report.buckets[0].net_revenue, 1_500);
        assert_eq!(report.buckets[0].orders, 1);
        assert_eq!(report.buckets[0].units_sold, 2);
        assert_eq!(report.buckets[0].average_order_value, 1_500);
        // Day 2: nothing qualifies — zero-filled.
        assert_eq!(report.buckets[1].net_revenue, 0);
        assert_eq!(report.buckets[1].orders, 0);
        // Day 3: fully refunded payment contributes gross + refunds, net 0.
        assert_eq!(report.buckets[2].gross_sales, 3_000);
        assert_eq!(report.buckets[2].net_revenue, 0);
        assert_eq!(report.totals.net_revenue, 1_500);
        assert_eq!(report.totals.orders, 1);
    }

    #[test]
    fn sales_weekly_and_monthly_bucket_counts() {
        let payments = vec![payment(1_000, 0, STATUS_PAID, date(2026, 12, 4))];
        let weekly = compute_sales(&[], &payments, date(2026, 11, 30), date(2026, 12, 13), Granularity::Week);
        assert_eq!(weekly.buckets.len(), 2);
        assert_eq!(weekly.buckets[0].period_start, "2026-11-30");
        assert_eq!(weekly.buckets[0].net_revenue, 1_000);
        let monthly = compute_sales(&[], &payments, date(2026, 10, 15), date(2026, 12, 4), Granularity::Month);
        assert_eq!(monthly.buckets.len(), 3);
        assert_eq!(monthly.buckets[2].period_start, "2026-12-01");
        assert_eq!(monthly.buckets[2].net_revenue, 1_000);
    }

    #[test]
    fn products_report_excludes_refunded_and_unpaid_orders() {
        let from = date(2026, 12, 1);
        let to = date(2026, 12, 31);
        let mut widget = product("Widget", 1_000, 10, 2, STATUS_ACTIVE);
        let pid = widget.id.unwrap();
        let buyer = ObjectId::new();
        let orders = vec![
            order(buyer, PAYMENT_PAID, vec![(pid, 1_000, 3)], date(2026, 12, 10)),
            order(buyer, PAYMENT_PARTIALLY_REFUNDED, vec![(pid, 1_000, 1)], date(2026, 12, 11)),
            order(buyer, PAYMENT_REFUNDED, vec![(pid, 1_000, 5)], date(2026, 12, 12)),
            order(buyer, PAYMENT_FAILED, vec![(pid, 1_000, 7)], date(2026, 12, 13)),
        ];
        widget.inventory.quantity = 10;
        let items = compute_products(&orders, &[widget], from, to, 50);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].units_sold, 4);
        assert_eq!(items[0].revenue, 4_000);
        assert_eq!(items[0].orders, 2);
        assert_eq!(items[0].current_stock, Some(10));
        // sell-through = 4 / (4 + 10) = 28.57%
        assert_eq!(items[0].sell_through_percent, Some(28.57));
    }

    #[test]
    fn customers_new_returning_and_repeat_rate() {
        let from = date(2026, 12, 1);
        let to = date(2026, 12, 31);
        let pid = ObjectId::new();
        // Veteran: registered long ago, bought before and inside range.
        let veteran = user("Veteran Vic", date(2026, 1, 15));
        // Rookie: registered inside range, first purchase inside range.
        let rookie = user("Rookie Rae", date(2026, 12, 5));
        // Ghost: registered inside range, never bought.
        let ghost = user("Ghost Gus", date(2026, 12, 6));
        let vid = veteran.id.unwrap();
        let rid = rookie.id.unwrap();
        let orders = vec![
            order(vid, PAYMENT_PAID, vec![(pid, 1_000, 1)], date(2026, 6, 1)),
            order(vid, PAYMENT_PAID, vec![(pid, 2_000, 1)], date(2026, 12, 10)),
            order(rid, PAYMENT_PAID, vec![(pid, 3_000, 1)], date(2026, 12, 12)),
            order(rid, PAYMENT_PENDING, vec![(pid, 3_000, 1)], date(2026, 12, 13)),
        ];
        let report = compute_customers(&[veteran, rookie, ghost], &orders, from, to);
        assert_eq!(report.total_customers, 3);
        assert_eq!(report.new_customers, 2); // rookie + ghost registered in range
        assert_eq!(report.active_customers, 2);
        assert_eq!(report.returning_customers, 1); // veteran
        assert_eq!(report.new_buyers, 1); // rookie
        // 2 buyers all time, 1 with >= 2 paid orders.
        assert_eq!(report.repeat_purchase_rate, 50.0);
        assert_eq!(report.average_orders_per_customer, 1.5);
        assert_eq!(report.top_customers.len(), 2);
        assert_eq!(report.top_customers[0].email, "veteran.vic@test.dev");
        assert_eq!(report.top_customers[0].total_spent, 3_000);
        assert_eq!(report.top_customers[0].orders, 2);
    }

    #[test]
    fn inventory_health_and_dead_stock() {
        let today = date(2026, 12, 4);
        let mut seller = product("Seller", 1_000, 5, 2, STATUS_ACTIVE);
        let mut stale = product("Stale", 2_000, 4, 1, STATUS_ACTIVE);
        let mut empty = product("Empty", 500, 0, 1, STATUS_ACTIVE);
        let archived = product("Old", 100, 9, 1, STATUS_ARCHIVED);
        let seller_id = seller.id.unwrap();
        let buyer = ObjectId::new();
        let orders = vec![order(
            buyer,
            PAYMENT_PAID,
            vec![(seller_id, 1_000, 1)],
            date(2026, 12, 1), // inside the 90-day window
        )];
        seller.inventory.quantity = 5;
        stale.inventory.quantity = 4;
        empty.inventory.quantity = 0;
        let report = compute_inventory(&[seller, stale, empty, archived], &orders, today, 90);
        assert_eq!(report.total_skus, 3); // archived excluded
        assert_eq!(report.total_units, 9);
        assert_eq!(report.retail_value, 5 * 1_000 + 4 * 2_000);
        assert_eq!(report.low_stock_count, 0);
        assert_eq!(report.out_of_stock_count, 1); // Empty
        // Stale never sold and holds stock -> dead. Seller sold recently.
        assert_eq!(report.dead_stock.len(), 1);
        assert_eq!(report.dead_stock[0].name, "Stale");
        assert_eq!(report.dead_stock[0].stock, 4);
        assert_eq!(report.dead_stock[0].retail_value, 8_000);
        assert_eq!(report.dead_stock[0].last_sale_at, None);
    }

    #[test]
    fn coupons_report_aggregates_redemptions_in_range() {
        let from = date(2026, 12, 1);
        let to = date(2026, 12, 31);
        let coupon = Coupon {
            id: Some(ObjectId::new()),
            code: "SAVE10".to_string(),
            description: String::new(),
            discount_type: "percentage".to_string(),
            discount_value: 10,
            minimum_order_amount: None,
            maximum_discount_amount: None,
            usage_limit: None,
            used_count: 3,
            per_user_limit: None,
            starts_at: None,
            expires_at: None,
            is_active: true,
            created_at: bson(date(2026, 1, 1)),
            updated_at: bson(date(2026, 1, 1)),
        };
        let cid = coupon.id.unwrap();
        let buyer = ObjectId::new();
        let pid = ObjectId::new();
        let mut o1 = order(buyer, PAYMENT_PAID, vec![(pid, 1_000, 1)], date(2026, 12, 10));
        o1.pricing.total = 900;
        let o1_id = o1.id.unwrap();
        let redemptions = vec![
            CouponRedemption {
                id: Some(ObjectId::new()),
                coupon_id: cid,
                user_id: buyer,
                order_id: o1_id,
                discount_amount: 100,
                created_at: bson(date(2026, 12, 10)),
            },
            CouponRedemption {
                id: Some(ObjectId::new()),
                coupon_id: cid,
                user_id: buyer,
                order_id: ObjectId::new(), // order outside fixture set
                discount_amount: 50,
                created_at: bson(date(2026, 11, 1)), // outside range
            },
        ];
        let report = compute_coupons(&[coupon], &redemptions, &[o1], from, to);
        assert_eq!(report.items.len(), 1);
        assert_eq!(report.items[0].redemptions, 1);
        assert_eq!(report.items[0].discount_given, 100);
        assert_eq!(report.items[0].revenue, 900);
        assert_eq!(report.total_redemptions, 1);
        assert_eq!(report.total_discount_given, 100);
    }

    #[test]
    fn carts_abandoned_after_24h() {
        let now = date(2026, 12, 4).and_hms_opt(12, 0, 0).unwrap().and_utc();
        let mk = |updated: NaiveDate, qty: i64| Cart {
            id: Some(ObjectId::new()),
            user_id: ObjectId::new(),
            items: if qty == 0 {
                Vec::new()
            } else {
                vec![CartItem {
                    id: ObjectId::new(),
                    product_id: ObjectId::new(),
                    variant_id: None,
                    quantity: qty,
                    added_at: bson(updated),
                }]
            },
            coupon_code: None,
            created_at: bson(updated),
            updated_at: bson(updated),
        };
        let carts = vec![
            mk(date(2026, 12, 4), 2),  // fresh, has items -> active
            mk(date(2026, 12, 2), 3),  // 2 days old -> abandoned
            mk(date(2026, 12, 1), 0),  // empty -> ignored
        ];
        let report = compute_carts(&carts, now);
        assert_eq!(report.total_carts, 3);
        assert_eq!(report.carts_with_items, 2);
        assert_eq!(report.active_carts, 1);
        assert_eq!(report.abandoned_carts, 1);
        assert_eq!(report.items_in_abandoned_carts, 3);
    }

    #[test]
    fn csv_escaping_and_documents() {
        assert_eq!(csv_escape("plain"), "plain");
        assert_eq!(csv_escape("a,b"), "\"a,b\"");
        assert_eq!(csv_escape("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(csv_escape("line\nbreak"), "\"line\nbreak\"");
        let doc = csv_document(&["a", "b"], &[vec!["1".to_string(), "x,y".to_string()]]);
        assert_eq!(doc, "a,b\r\n1,\"x,y\"\r\n");
    }

    #[test]
    fn orders_csv_includes_range_rows_with_email() {
        let buyer = user("Buyer Bea", date(2026, 1, 1));
        let bid = buyer.id.unwrap();
        let pid = ObjectId::new();
        let mut o = order(bid, PAYMENT_PAID, vec![(pid, 1_500, 2)], date(2026, 12, 3));
        o.order_number = "CZ-20261203-000007".to_string();
        o.order_status = ORDER_PENDING.to_string();
        let csv = orders_csv(&[o], &[buyer], date(2026, 12, 1), date(2026, 12, 31));
        let lines: Vec<&str> = csv.trim_end().lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("order_number,created_at,customer_email"));
        assert!(lines[1].contains("CZ-20261203-000007"));
        assert!(lines[1].contains("buyer.bea@test.dev"));
        assert!(lines[1].ends_with(",3000"));
        // Cancelled orders are excluded only by the range, not by status:
        let mut cancelled = order(bid, PAYMENT_FAILED, vec![(pid, 100, 1)], date(2026, 12, 5));
        cancelled.order_status = ORDER_CANCELLED.to_string();
        let csv2 = orders_csv(&[cancelled], &[], date(2026, 12, 1), date(2026, 12, 31));
        assert_eq!(csv2.trim_end().lines().count(), 2);
    }

    #[test]
    fn customer_export_sorted_by_spend() {
        let pid = ObjectId::new();
        let big = user("Big Spender", date(2026, 1, 1));
        let small = user("Small Spender", date(2026, 1, 1));
        let orders = vec![
            order(big.id.unwrap(), PAYMENT_PAID, vec![(pid, 5_000, 1)], date(2026, 12, 1)),
            order(small.id.unwrap(), PAYMENT_PAID, vec![(pid, 500, 1)], date(2026, 12, 2)),
            order(small.id.unwrap(), PAYMENT_PENDING, vec![(pid, 999_999, 1)], date(2026, 12, 3)),
        ];
        let rows = compute_customer_export(&[big, small], &orders);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "Big Spender");
        assert_eq!(rows[1].total_spent, 500); // pending order excluded
    }
}
