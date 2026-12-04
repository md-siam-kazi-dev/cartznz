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
