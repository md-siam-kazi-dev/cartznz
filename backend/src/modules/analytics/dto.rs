use serde::{Deserialize, Serialize};

use crate::modules::inventory::dto::LowStockEntry;

#[derive(Debug, Deserialize)]
pub struct OverviewQuery {
    /// Window for the revenue series, in days (default 30, max 365).
    #[serde(default)]
    pub days: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RevenuePoint {
    /// UTC date, `YYYY-MM-DD`.
    pub date: String,
    /// Net revenue in cents for payments created that day.
    pub revenue: i64,
    pub orders: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecentOrderSummary {
    pub id: String,
    pub order_number: String,
    pub customer_name: String,
    pub total: i64,
    pub order_status: String,
    pub payment_status: String,
    pub item_count: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct BestSeller {
    pub product_id: String,
    pub name: String,
    pub image: Option<String>,
    pub units: i64,
    /// Gross item revenue in cents (unit price × quantity).
    pub revenue: i64,
}

/// Admin dashboard overview (Phase 5) — PRD section 6.1.
#[derive(Debug, Clone, Serialize)]
pub struct DashboardOverview {
    pub days: i64,
    /// Net revenue in cents — see `service::compute_overview` for the
    /// precise definition.
    pub total_revenue: i64,
    /// All orders except cancelled ones.
    pub total_orders: u64,
    pub total_products: u64,
    pub total_customers: u64,
    pub units_sold: i64,
    pub pending_orders: u64,
    pub low_stock_count: usize,
    /// Net revenue / number of paid orders, in cents.
    pub average_order_value: i64,
    pub paid_orders: u64,
    pub recent_orders: Vec<RecentOrderSummary>,
    pub best_selling_products: Vec<BestSeller>,
    pub low_stock: Vec<LowStockEntry>,
    pub revenue_series: Vec<RevenuePoint>,
}

// ---------------------------------------------------------------------------
// Phase 6 — dedicated analytics reports (PRD section 6.9).
//
// All money is integer USD cents. Ranges are inclusive UTC dates
// (`YYYY-MM-DD`); when omitted, `to` defaults to today (UTC) and
// `from` to 29 days before `to`. A range may span at most 366 days.
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct SalesQuery {
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    /// `day` (default), `week` (ISO weeks starting Monday) or `month`.
    #[serde(default)]
    pub granularity: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SalesBucket {
    /// Bucket start date, `YYYY-MM-DD` (the day itself for daily
    /// granularity, the Monday for weekly, the 1st for monthly).
    pub period_start: String,
    /// Σ payment amounts (before refunds) for revenue-status payments
    /// created in this bucket, in cents.
    pub gross_sales: i64,
    /// Σ refunded amounts on those payments, in cents.
    pub refunds: i64,
    /// gross_sales − refunds — the shared net-revenue definition.
    pub net_revenue: i64,
    /// Orders created in this bucket with paymentStatus paid or
    /// partially_refunded.
    pub orders: u64,
    /// Units across those orders' item snapshots.
    pub units_sold: i64,
    /// net_revenue / orders for the bucket (0 when no paid orders).
    pub average_order_value: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SalesTotals {
    pub gross_sales: i64,
    pub refunds: i64,
    pub net_revenue: i64,
    pub orders: u64,
    pub units_sold: i64,
    pub average_order_value: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SalesReport {
    pub from: String,
    pub to: String,
    pub granularity: String,
    pub buckets: Vec<SalesBucket>,
    pub totals: SalesTotals,
}

#[derive(Debug, Deserialize)]
pub struct ProductsQuery {
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    /// Max rows returned (default 50, max 200), sorted by revenue desc.
    #[serde(default)]
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProductPerformance {
    pub product_id: String,
    pub name: String,
    pub sku: String,
    pub image: Option<String>,
    pub status: String,
    pub units_sold: i64,
    /// Σ line totals (unit price × quantity) over qualifying orders.
    /// Order-level refunds are NOT allocated to individual products
    /// (a partial refund cannot be attributed to a line), so this is
    /// gross item revenue — see reports.rs for the full rule.
    pub revenue: i64,
    /// Distinct qualifying orders containing the product.
    pub orders: u64,
    /// Currently available stock (quantity − reserved) summed over
    /// the product's tracked inventory; null when the product tracks
    /// no inventory.
    pub current_stock: Option<i64>,
    /// units_sold / (units_sold + current_stock) × 100, one decimal;
    /// null when stock is untracked or the denominator is zero.
    pub sell_through_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProductsReport {
    pub from: String,
    pub to: String,
    pub items: Vec<ProductPerformance>,
}

#[derive(Debug, Deserialize)]
pub struct RangeQuery {
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TopCustomer {
    pub user_id: String,
    pub name: String,
    pub email: String,
    /// Paid / partially-refunded orders, all time.
    pub orders: u64,
    /// Σ order totals of those orders, in cents.
    pub total_spent: i64,
    pub last_order_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CustomersReport {
    pub from: String,
    pub to: String,
    /// All registered customers (role = customer), current total.
    pub total_customers: u64,
    /// Customers whose account was created inside the range.
    pub new_customers: u64,
    /// Distinct customers with a paid order inside the range.
    pub active_customers: u64,
    /// Active customers whose first-ever paid order falls inside the
    /// range (first-time buyers).
    pub new_buyers: u64,
    /// Active customers who already had a paid order before the range.
    pub returning_customers: u64,
    /// All-time: of customers with ≥1 paid order, the share with ≥2,
    /// as a percentage with two decimals.
    pub repeat_purchase_rate: f64,
    /// All-time paid orders / customers with ≥1 paid order, two
    /// decimals (0 when there are no buyers yet).
    pub average_orders_per_customer: f64,
    pub top_customers: Vec<TopCustomer>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeadStockEntry {
    pub product_id: String,
    pub name: String,
    pub sku: String,
    /// Available units tied up in this product.
    pub stock: i64,
    /// stock × selling price, in cents.
    pub retail_value: i64,
    /// Most recent paid-order sale date (`YYYY-MM-DD`), null when the
    /// product has never sold.
    pub last_sale_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct InventoryReport {
    /// Non-archived product SKUs plus variant SKUs.
    pub total_skus: u64,
    /// Available units (quantity − reserved) over tracked inventory.
    pub total_units: i64,
    /// Reserved units over tracked inventory.
    pub reserved_units: i64,
    /// Σ available × selling price over tracked inventory, in cents.
    /// Products carry no cost field, so this is RETAIL value at
    /// selling price — never a cost valuation.
    pub retail_value: i64,
    pub retail_value_basis: String,
    /// Tracked rows with 0 < available ≤ low-stock threshold.
    pub low_stock_count: usize,
    /// Tracked rows with available ≤ 0.
    pub out_of_stock_count: usize,
    /// Window (days) used for the dead-stock list.
    pub dead_stock_days: i64,
    /// Active products with stock available but no paid sale inside
    /// the dead-stock window, worst value first.
    pub dead_stock: Vec<DeadStockEntry>,
}

#[derive(Debug, Deserialize)]
pub struct InventoryQuery {
    /// Dead-stock window in days (default 90, max 365).
    #[serde(default)]
    pub dead_stock_days: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CouponPerformance {
    pub coupon_id: String,
    pub code: String,
    pub is_active: bool,
    /// Redemptions recorded inside the range.
    pub redemptions: u64,
    /// Σ discount amounts of those redemptions, in cents.
    pub discount_given: i64,
    /// Σ totals of the orders those redemptions belong to, in cents.
    /// This is the full value of coupon orders, not incremental
    /// revenue caused by the coupon.
    pub revenue: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CouponsReport {
    pub from: String,
    pub to: String,
    pub items: Vec<CouponPerformance>,
    pub total_redemptions: u64,
    pub total_discount_given: i64,
    pub total_revenue: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct CartsReport {
    /// All server cart documents.
    pub total_carts: u64,
    pub carts_with_items: u64,
    /// Carts with items, updated within the last 24 hours.
    pub active_carts: u64,
    /// Carts with items, not updated for over 24 hours. A completed
    /// checkout clears the cart, so items still present were not
    /// purchased — that is the abandonment definition used here.
    pub abandoned_carts: u64,
    pub abandoned_after_hours: i64,
    /// Σ item quantities sitting in abandoned carts.
    pub items_in_abandoned_carts: i64,
    pub definition: String,
}

#[derive(Debug, Deserialize)]
pub struct ExportQuery {
    /// `sales`, `products`, `customers` or `orders`.
    #[serde(rename = "type")]
    pub export_type: String,
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    /// Only used by the sales export (default `day`).
    #[serde(default)]
    pub granularity: Option<String>,
}
