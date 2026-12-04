/** Phase 6 analytics reports (PRD section 6.9). Money is integer USD cents. */

export type Granularity = "day" | "week" | "month";

export interface SalesBucket {
  period_start: string;
  gross_sales: number;
  refunds: number;
  net_revenue: number;
  orders: number;
  units_sold: number;
  average_order_value: number;
}

export interface SalesTotals {
  gross_sales: number;
  refunds: number;
  net_revenue: number;
  orders: number;
  units_sold: number;
  average_order_value: number;
}

export interface SalesReport {
  from: string;
  to: string;
  granularity: Granularity;
  buckets: SalesBucket[];
  totals: SalesTotals;
}

export interface ProductPerformance {
  product_id: string;
  name: string;
  sku: string;
  image: string | null;
  status: string;
  units_sold: number;
  revenue: number;
  orders: number;
  current_stock: number | null;
  sell_through_percent: number | null;
}

export interface ProductsReport {
  from: string;
  to: string;
  items: ProductPerformance[];
}

export interface TopCustomer {
  user_id: string;
  name: string;
  email: string;
  orders: number;
  total_spent: number;
  last_order_at: string;
}

export interface CustomersReport {
  from: string;
  to: string;
  total_customers: number;
  new_customers: number;
  active_customers: number;
  new_buyers: number;
  returning_customers: number;
  repeat_purchase_rate: number;
  average_orders_per_customer: number;
  top_customers: TopCustomer[];
}

export interface DeadStockEntry {
  product_id: string;
  name: string;
  sku: string;
  stock: number;
  retail_value: number;
  last_sale_at: string | null;
}

export interface InventoryReport {
  total_skus: number;
  total_units: number;
  reserved_units: number;
  retail_value: number;
  retail_value_basis: string;
  low_stock_count: number;
  out_of_stock_count: number;
  dead_stock_days: number;
  dead_stock: DeadStockEntry[];
}

export interface CouponPerformance {
  coupon_id: string;
  code: string;
  is_active: boolean;
  redemptions: number;
  discount_given: number;
  revenue: number;
}

export interface CouponsReport {
  from: string;
  to: string;
  items: CouponPerformance[];
  total_redemptions: number;
  total_discount_given: number;
  total_revenue: number;
}

export interface CartsReport {
  total_carts: number;
  carts_with_items: number;
  active_carts: number;
  abandoned_carts: number;
  abandoned_after_hours: number;
  items_in_abandoned_carts: number;
  definition: string;
}

export type ExportType = "sales" | "products" | "customers" | "orders";

export interface RangeParams {
  from: string;
  to: string;
}
