//! Dashboard overview aggregation (Phase 5) — PRD section 6.1, plus
//! the Phase 6 report entry points, which delegate their math to the
//! pure functions in `reports.rs`. At MVP volumes computing in Rust
//! over fetched documents is simpler, correct, and — importantly —
//! unit-testable as pure functions.
//!
//! Definitions (kept precise on purpose):
//!   * **Net revenue** = Σ over payments whose status is `paid`,
//!     `partially_refunded`, or `refunded` of (amount − refundedAmount).
//!     A fully refunded payment therefore contributes 0, a partially
//!     refunded one contributes what the store kept.
//!   * **Paid orders** = orders with paymentStatus `paid` or
//!     `partially_refunded`. Units sold and best sellers are computed
//!     over these orders.
//!   * **Revenue series** groups payments by their creation day
//!     (UTC), netting each payment's refunds against its own day, so
//!     the series sums to net revenue over any window.
//!   * **Average order value** = net revenue / paid order count.

use std::collections::HashMap;

use mongodb::bson::oid::ObjectId;

use mongodb::bson::doc;

use crate::{
    common::errors::{AppError, AppResult},
    modules::{
        audit::service::AuditService,
        cart::repository::CartRepository,
        coupons::repository::CouponRepository,
        inventory::service::InventoryService,
        orders::{
            model::{Order, ORDER_CANCELLED, ORDER_PENDING},
            repository::OrderRepository,
        },
        payments::{model::Payment, repository::PaymentRepository},
        products::{model::STATUS_ACTIVE, repository::ProductRepository},
        users::{model::ROLE_CUSTOMER, repository::UserRepository},
    },
};

use super::{
    dto::{
        BestSeller, CartsReport, CouponsReport, CustomersReport, DashboardOverview, ExportQuery,
        InventoryQuery, InventoryReport, ProductsQuery, ProductsReport, RangeQuery,
        RecentOrderSummary, RevenuePoint, SalesQuery, SalesReport,
    },
    reports::{
        self, compute_carts, compute_coupons, compute_customer_export, compute_customers,
        compute_inventory, compute_products, compute_sales, customers_csv, is_paid_order,
        is_revenue_payment, orders_csv, payment_net, products_csv, sales_csv, Granularity,
    },
};

fn rfc3339(dt: mongodb::bson::DateTime) -> String {
    chrono::DateTime::from_timestamp_millis(dt.timestamp_millis())
        .map(|c| c.to_rfc3339())
        .unwrap_or_default()
}

/// The computed core of the overview (everything except the counts
/// that come straight from other collections).
#[derive(Debug, Clone)]
pub struct OverviewCore {
    pub net_revenue: i64,
    pub total_orders: u64,
    pub units_sold: i64,
    pub pending_orders: u64,
    pub paid_orders: u64,
    pub average_order_value: i64,
    pub recent_orders: Vec<RecentOrderSummary>,
    pub best_selling_products: Vec<BestSeller>,
    pub revenue_series: Vec<RevenuePoint>,
}

/// Pure KPI computation over order/payment fixtures.
pub fn compute_overview(
    orders: &[Order],
    payments: &[Payment],
    days: i64,
    today: chrono::NaiveDate,
) -> OverviewCore {
    let net_revenue: i64 = payments
        .iter()
        .filter(|p| is_revenue_payment(p))
        .map(|p| payment_net(p))
        .sum();

    let total_orders = orders
        .iter()
        .filter(|o| o.order_status != ORDER_CANCELLED)
        .count() as u64;
    let pending_orders = orders
        .iter()
        .filter(|o| o.order_status == ORDER_PENDING)
        .count() as u64;

    let paid_orders_vec: Vec<&Order> = orders.iter().filter(|o| is_paid_order(o)).collect();
    let paid_orders = paid_orders_vec.len() as u64;
    let units_sold: i64 = paid_orders_vec
        .iter()
        .flat_map(|o| o.items.iter().map(|i| i.quantity))
        .sum();
    let average_order_value = if paid_orders == 0 {
        0
    } else {
        (net_revenue as f64 / paid_orders as f64).round() as i64
    };

    // Recent orders: input is expected newest-first (repository
    // order); sort defensively by creation time descending.
    let mut sorted: Vec<&Order> = orders.iter().collect();
    sorted.sort_by_key(|o| std::cmp::Reverse(o.created_at.timestamp_millis()));
    let recent_orders = sorted
        .iter()
        .take(10)
        .map(|o| RecentOrderSummary {
            id: o.id.map(|id| id.to_hex()).unwrap_or_default(),
            order_number: o.order_number.clone(),
            customer_name: o.shipping_address.full_name.clone(),
            total: o.pricing.total,
            order_status: o.order_status.clone(),
            payment_status: o.payment_status.clone(),
            item_count: o.items.iter().map(|i| i.quantity).sum(),
            created_at: rfc3339(o.created_at),
        })
        .collect();

    // Best sellers over paid orders.
    let mut by_product: HashMap<ObjectId, BestSeller> = HashMap::new();
    for order in &paid_orders_vec {
        for item in &order.items {
            let entry = by_product
                .entry(item.product_id)
                .or_insert_with(|| BestSeller {
                    product_id: item.product_id.to_hex(),
                    name: item.name.clone(),
                    image: item.image.clone(),
                    units: 0,
                    revenue: 0,
                });
            entry.units += item.quantity;
            entry.revenue += item.unit_price * item.quantity;
        }
    }
    let mut best_selling_products: Vec<BestSeller> = by_product.into_values().collect();
    best_selling_products.sort_by(|a, b| {
        b.units
            .cmp(&a.units)
            .then_with(|| b.revenue.cmp(&a.revenue))
            .then_with(|| a.name.cmp(&b.name))
    });
    best_selling_products.truncate(5);

    // Revenue series: zero-filled per-day buckets over the window.
    let days = days.clamp(1, 365);
    let start = today - chrono::Duration::days(days - 1);
    let mut buckets: HashMap<chrono::NaiveDate, (i64, u64)> = HashMap::new();
    for payment in payments.iter().filter(|p| is_revenue_payment(p)) {
        let date = chrono::DateTime::from_timestamp_millis(payment.created_at.timestamp_millis())
            .map(|dt| dt.date_naive())
            .unwrap_or(today);
        if date < start || date > today {
            continue;
        }
        let entry = buckets.entry(date).or_insert((0, 0));
        entry.0 += payment_net(payment);
        entry.1 += 1;
    }
    let revenue_series = (0..days)
        .map(|offset| {
            let date = start + chrono::Duration::days(offset);
            let (revenue, count) = buckets.get(&date).copied().unwrap_or((0, 0));
            RevenuePoint {
                date: date.format("%Y-%m-%d").to_string(),
                revenue,
                orders: count,
            }
        })
        .collect();

    OverviewCore {
        net_revenue,
        total_orders,
        units_sold,
        pending_orders,
        paid_orders,
        average_order_value,
        recent_orders,
        best_selling_products,
        revenue_series,
    }
}

#[derive(Clone)]
pub struct AnalyticsService {
    orders: OrderRepository,
    payments: PaymentRepository,
    products: ProductRepository,
    users: UserRepository,
    coupons: CouponRepository,
    carts: CartRepository,
    inventory: InventoryService,
    audit: AuditService,
}

impl AnalyticsService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            orders: OrderRepository::new(db),
            payments: PaymentRepository::new(db),
            products: ProductRepository::new(db),
            users: UserRepository::new(db),
            coupons: CouponRepository::new(db),
            carts: CartRepository::new(db),
            inventory: InventoryService::new(db),
            audit: AuditService::new(db),
        }
    }

    pub async fn overview(&self, days: i64) -> AppResult<DashboardOverview> {
        let days = days.clamp(1, 365);
        let orders = self.orders.list_all().await?;
        let payments = self.payments.list_all().await?;
        let today = chrono::Utc::now().date_naive();
        let core = compute_overview(&orders, &payments, days, today);

        let total_products = self.products.count_by_status(STATUS_ACTIVE).await?;
        let total_customers = self.users.count_by_role(ROLE_CUSTOMER).await?;
        let low_stock = self.inventory.low_stock().await?;
        let low_stock_count = low_stock.len();
        let low_stock_top: Vec<_> = low_stock.into_iter().take(10).collect();

        Ok(DashboardOverview {
            days,
            total_revenue: core.net_revenue,
            total_orders: core.total_orders,
            total_products,
            total_customers,
            units_sold: core.units_sold,
            pending_orders: core.pending_orders,
            low_stock_count,
            average_order_value: core.average_order_value,
            paid_orders: core.paid_orders,
            recent_orders: core.recent_orders,
            best_selling_products: core.best_selling_products,
            low_stock: low_stock_top,
            revenue_series: core.revenue_series,
        })
    }

    // --- Phase 6 reports -------------------------------------------------
    //
    // Each method fetches the documents it needs and delegates the
    // math to the pure functions in `reports.rs` (unit-tested with
    // fixtures). Range/granularity validation lives there too.

    fn today() -> chrono::NaiveDate {
        chrono::Utc::now().date_naive()
    }

    pub async fn sales(&self, query: &SalesQuery) -> AppResult<SalesReport> {
        let (from, to) = reports::resolve_range(
            query.from.as_deref(),
            query.to.as_deref(),
            Self::today(),
        )?;
        let granularity = Granularity::parse(query.granularity.as_deref())?;
        let orders = self.orders.list_all().await?;
        let payments = self.payments.list_all().await?;
        Ok(compute_sales(&orders, &payments, from, to, granularity))
    }

    pub async fn products_report(&self, query: &ProductsQuery) -> AppResult<ProductsReport> {
        let (from, to) = reports::resolve_range(
            query.from.as_deref(),
            query.to.as_deref(),
            Self::today(),
        )?;
        let limit = query.limit.unwrap_or(50).clamp(1, 200) as usize;
        let orders = self.orders.list_all().await?;
        let products = self.products.list_all().await?;
        Ok(ProductsReport {
            from: from.format("%Y-%m-%d").to_string(),
            to: to.format("%Y-%m-%d").to_string(),
            items: compute_products(&orders, &products, from, to, limit),
        })
    }

    pub async fn customers_report(&self, query: &RangeQuery) -> AppResult<CustomersReport> {
        let (from, to) = reports::resolve_range(
            query.from.as_deref(),
            query.to.as_deref(),
            Self::today(),
        )?;
        let users = self.users.list_all().await?;
        let orders = self.orders.list_all().await?;
        Ok(compute_customers(&users, &orders, from, to))
    }

    pub async fn inventory_report(&self, query: &InventoryQuery) -> AppResult<InventoryReport> {
        let products = self.products.list_all().await?;
        let orders = self.orders.list_all().await?;
        Ok(compute_inventory(
            &products,
            &orders,
            Self::today(),
            query.dead_stock_days.unwrap_or(90),
        ))
    }

    pub async fn coupons_report(&self, query: &RangeQuery) -> AppResult<CouponsReport> {
        let (from, to) = reports::resolve_range(
            query.from.as_deref(),
            query.to.as_deref(),
            Self::today(),
        )?;
        let coupons = self.coupons.list_all_coupons().await?;
        let redemptions = self.coupons.list_all_redemptions().await?;
        let orders = self.orders.list_all().await?;
        Ok(compute_coupons(&coupons, &redemptions, &orders, from, to))
    }

    pub async fn carts_report(&self) -> AppResult<CartsReport> {
        let carts = self.carts.list_all().await?;
        Ok(compute_carts(&carts, chrono::Utc::now()))
    }

    /// Build a CSV export and audit-log it (Phase 5 audit module).
    /// Returns `(filename, csv_body)`. The export types are `sales`,
    /// `products`, `customers` and `orders`; anything else is a 422.
    pub async fn export(
        &self,
        actor_id: ObjectId,
        query: &ExportQuery,
    ) -> AppResult<(String, String)> {
        let (from, to) = reports::resolve_range(
            query.from.as_deref(),
            query.to.as_deref(),
            Self::today(),
        )?;
        let content = match query.export_type.as_str() {
            "sales" => {
                let granularity = Granularity::parse(query.granularity.as_deref())?;
                let orders = self.orders.list_all().await?;
                let payments = self.payments.list_all().await?;
                sales_csv(&compute_sales(&orders, &payments, from, to, granularity))
            }
            "products" => {
                let orders = self.orders.list_all().await?;
                let products = self.products.list_all().await?;
                // Exports are not truncated to the UI page limit.
                products_csv(&compute_products(&orders, &products, from, to, usize::MAX))
            }
            "customers" => {
                let users = self.users.list_all().await?;
                let orders = self.orders.list_all().await?;
                customers_csv(&compute_customer_export(&users, &orders))
            }
            "orders" => {
                let orders = self.orders.list_all().await?;
                let users = self.users.list_all().await?;
                orders_csv(&orders, &users, from, to)
            }
            other => {
                return Err(AppError::Validation(format!(
                    "type must be sales, products, customers or orders, got '{other}'"
                )));
            }
        };
        self.audit
            .record(
                actor_id,
                "analytics.export",
                "analytics",
                query.export_type.clone(),
                doc! {
                    "type": query.export_type.as_str(),
                    "from": from.format("%Y-%m-%d").to_string(),
                    "to": to.format("%Y-%m-%d").to_string(),
                },
            )
            .await;
        let filename = format!(
            "cartznz-{}-{}-{}.csv",
            query.export_type,
            from.format("%Y%m%d"),
            to.format("%Y%m%d")
        );
        Ok((filename, content))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::{
        addresses::model::ShippingAddress,
        orders::{
            model::{
                OrderItem, ORDER_CONFIRMED, ORDER_DELIVERED, PAYMENT_FAILED, PAYMENT_PAID,
                PAYMENT_PARTIALLY_REFUNDED, PAYMENT_PENDING,
            },
            pricing::Pricing,
        },
        payments::model::{STATUS_PAID, STATUS_PARTIALLY_REFUNDED, STATUS_REFUNDED},
    };

    fn order(
        number: &str,
        order_status: &str,
        payment_status: &str,
        items: Vec<(i64, i64)>, // (unit_price, quantity)
        created_millis: i64,
    ) -> Order {
        // One shared product across all fixture orders.
        let product_id =
            ObjectId::parse_str("64b64c2f4f5a6b7c8d9e0f01").unwrap();
        Order {
            id: Some(ObjectId::new()),
            order_number: number.to_string(),
            user_id: ObjectId::new(),
            items: items
                .iter()
                .map(|(price, qty)| OrderItem {
                    product_id,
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
                subtotal: items.iter().map(|(p, q)| p * q).sum(),
                discount: 0,
                shipping_cost: 0,
                tax: 0,
                total: items.iter().map(|(p, q)| p * q).sum(),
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
            order_status: order_status.to_string(),
            shipping: Default::default(),
            customer_note: None,
            admin_note: None,
            idempotency_key: "test-key".to_string(),
            status_history: Vec::new(),
            created_at: mongodb::bson::DateTime::from_millis(created_millis),
            updated_at: mongodb::bson::DateTime::from_millis(created_millis),
        }
    }

    fn payment(amount: i64, refunded: i64, status: &str, created_millis: i64) -> Payment {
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
            created_at: mongodb::bson::DateTime::from_millis(created_millis),
            updated_at: mongodb::bson::DateTime::from_millis(created_millis),
        }
    }

    fn today() -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 4).unwrap()
    }

    fn millis_for(date: chrono::NaiveDate) -> i64 {
        date.and_hms_opt(12, 0, 0).unwrap().and_utc().timestamp_millis()
    }

    #[test]
    fn net_revenue_nets_out_refunds() {
        let payments = vec![
            payment(10_000, 0, STATUS_PAID, millis_for(today())),
            payment(5_000, 2_000, STATUS_PARTIALLY_REFUNDED, millis_for(today())),
            payment(3_000, 3_000, STATUS_REFUNDED, millis_for(today())),
            payment(9_999, 0, "pending", millis_for(today())),
            payment(9_999, 0, "failed", millis_for(today())),
        ];
        let core = compute_overview(&[], &payments, 30, today());
        assert_eq!(core.net_revenue, 10_000 + 3_000 + 0);
    }

    #[test]
    fn order_kpis() {
        let orders = vec![
            order("CZ-1", ORDER_DELIVERED, PAYMENT_PAID, vec![(1_000, 2)], millis_for(today())),
            order("CZ-2", ORDER_PENDING, PAYMENT_PENDING, vec![(500, 1)], millis_for(today())),
            order("CZ-3", ORDER_CANCELLED, PAYMENT_FAILED, vec![(500, 1)], millis_for(today())),
            order("CZ-4", ORDER_CONFIRMED, PAYMENT_PARTIALLY_REFUNDED, vec![(2_000, 3)], millis_for(today())),
        ];
        let payments = vec![payment(8_000, 1_000, STATUS_PARTIALLY_REFUNDED, millis_for(today()))];
        let core = compute_overview(&orders, &payments, 30, today());
        assert_eq!(core.total_orders, 3); // cancelled excluded
        assert_eq!(core.pending_orders, 1);
        assert_eq!(core.paid_orders, 2);
        assert_eq!(core.units_sold, 5);
        assert_eq!(core.average_order_value, 3_500); // 7000 net / 2 paid orders
        assert_eq!(core.recent_orders.len(), 4);
        assert_eq!(core.best_selling_products.len(), 1);
        assert_eq!(core.best_selling_products[0].units, 5);
    }

    #[test]
    fn revenue_series_zero_filled() {
        let yesterday = today() - chrono::Duration::days(1);
        let payments = vec![
            payment(1_000, 0, STATUS_PAID, millis_for(today())),
            payment(2_000, 500, STATUS_PARTIALLY_REFUNDED, millis_for(yesterday)),
            payment(7_000, 0, STATUS_PAID, millis_for(today() - chrono::Duration::days(40))),
        ];
        let core = compute_overview(&[], &payments, 3, today());
        assert_eq!(core.revenue_series.len(), 3);
        assert_eq!(core.revenue_series[0].revenue, 0); // two days ago: empty
        assert_eq!(core.revenue_series[1].revenue, 1_500); // yesterday, net of refund
        assert_eq!(core.revenue_series[1].orders, 1);
        assert_eq!(core.revenue_series[2].revenue, 1_000); // today
        assert_eq!(core.revenue_series[2].date, "2026-12-04");
    }
}
