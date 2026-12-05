import type { Order } from "@/types/shop";

/** Admin API shapes (Phase 5). Field names mirror the Rust DTOs. */

// --- Dashboard overview -------------------------------------------------

export interface RevenuePoint {
  date: string;
  revenue: number;
  orders: number;
}

export interface RecentOrderSummary {
  id: string;
  order_number: string;
  customer_name: string;
  total: number;
  order_status: string;
  payment_status: string;
  item_count: number;
  created_at: string;
}

export interface BestSeller {
  product_id: string;
  name: string;
  image: string | null;
  units: number;
  revenue: number;
}

export interface LowStockRow {
  product_id: string;
  product_name: string;
  product_slug: string;
  sku: string;
  variant_id: string | null;
  variant_name: string | null;
  quantity: number;
  reserved: number;
  available: number;
  low_stock_threshold: number;
}

export interface DashboardOverview {
  days: number;
  total_revenue: number;
  total_orders: number;
  total_products: number;
  total_customers: number;
  units_sold: number;
  pending_orders: number;
  low_stock_count: number;
  average_order_value: number;
  paid_orders: number;
  recent_orders: RecentOrderSummary[];
  best_selling_products: BestSeller[];
  low_stock: LowStockRow[];
  revenue_series: RevenuePoint[];
}

// --- Orders ---------------------------------------------------------------

export interface AdminCustomerSummary {
  id: string;
  name: string;
  email: string;
  phone: string | null;
  created_at: string;
}

export interface AdminPayment {
  id: string;
  provider: string;
  payment_method: string;
  provider_transaction_id: string | null;
  amount: number;
  refunded_amount: number;
  refund_ids: string[];
  currency: string;
  status: string;
  paid_at: string | null;
  created_at: string;
}

export interface AdminShipping {
  provider: string | null;
  tracking_number: string | null;
  tracking_url: string | null;
  shipped_at: string | null;
  delivered_at: string | null;
}

export interface AdminOrderListItem extends Order {
  user_id: string;
  customer_name: string;
  customer_email: string;
}

export interface AdminOrderDetail extends Order {
  user_id: string;
  admin_note: string | null;
  shipping: AdminShipping;
  customer: AdminCustomerSummary;
  payments: AdminPayment[];
  allowed_transitions: string[];
}

export interface RefundResult {
  order: Order;
  payment: AdminPayment;
  refunded_cents: number;
  refund_id: string;
}

// --- Customers --------------------------------------------------------------

export interface AdminCustomerListItem {
  id: string;
  name: string;
  email: string;
  phone: string | null;
  role: string;
  is_active: boolean;
  email_verified: boolean;
  created_at: string;
  updated_at: string;
  order_count: number;
  paid_order_count: number;
  total_spent: number;
}

export interface AdminCustomerDetail extends AdminCustomerListItem {
  addresses_count: number;
  orders: {
    items: Order[];
    pagination: {
      page: number;
      limit: number;
      total_items: number;
      total_pages: number;
    };
  };
}

// --- Coupons ------------------------------------------------------------------

export interface Coupon {
  id: string;
  code: string;
  description: string;
  discount_type: "percentage" | "fixed";
  discount_value: number;
  minimum_order_amount: number | null;
  maximum_discount_amount: number | null;
  usage_limit: number | null;
  used_count: number;
  per_user_limit: number | null;
  starts_at: string | null;
  expires_at: string | null;
  is_active: boolean;
  created_at: string;
  updated_at: string;
}

export interface CouponInput {
  code: string;
  description?: string;
  discount_type: "percentage" | "fixed";
  discount_value: number;
  minimum_order_amount?: number | null;
  maximum_discount_amount?: number | null;
  usage_limit?: number | null;
  per_user_limit?: number | null;
  starts_at?: string | null;
  expires_at?: string | null;
  is_active?: boolean;
}

// --- Store settings -----------------------------------------------------------

/** Store settings (DATABASE.md section 18). Unlike the DTOs above,
 *  the settings API shape is camelCase, mirroring the Rust
 *  `StoreSettings` model. Money is integer USD cents. */
export interface StoreSettings {
  storeName: string;
  /** Always "USD" — the store sells in USD only. */
  currency: string;
  market: string;
  supportEmail: string;
  supportPhone: string | null;
  shipping: {
    /** Flat shipping charge, integer USD cents. */
    defaultShippingCost: number;
    /** Post-discount subtotal (cents) at or above which shipping is free. */
    freeShippingThreshold: number;
  };
  tax: {
    enabled: boolean;
    /** Percentage rate, 0–100. */
    rate: number;
  };
}

// --- Reviews ------------------------------------------------------------------

export interface StoreReply {
  message: string;
  responded_by: string;
  responded_at: string;
  is_store_reply: boolean;
}

export interface Review {
  id: string;
  product_id: string;
  user_id: string;
  user_name: string;
  order_id: string | null;
  rating: number;
  title: string | null;
  comment: string;
  images: string[];
  is_verified_purchase: boolean;
  status: "pending" | "approved" | "rejected" | "hidden";
  admin_response: StoreReply | null;
  created_at: string;
  updated_at: string;
}

export interface RatingSummary {
  average: number;
  count: number;
  distribution: Record<"1" | "2" | "3" | "4" | "5", number>;
}

export interface PublicReviewList {
  summary: RatingSummary;
  items: Review[];
  pagination: {
    page: number;
    limit: number;
    total_items: number;
    total_pages: number;
  };
}

export interface ReviewEligibility {
  can_review: boolean;
  reason: "not_purchased" | "already_reviewed" | null;
  existing_review: Review | null;
}
