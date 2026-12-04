/** Shopping types mirror the Phase 4 Rust API DTOs.
 *  Money is always integer USD cents. */

export interface Address {
  id: string;
  full_name: string;
  phone: string;
  address_line1: string;
  address_line2: string | null;
  city: string;
  state: string;
  postal_code: string;
  country: string;
  label: string;
  is_default: boolean;
  created_at: string;
  updated_at: string;
}

export interface AddressInput {
  full_name: string;
  phone: string;
  address_line1: string;
  address_line2?: string | null;
  city: string;
  state: string;
  postal_code: string;
  country: string;
  label?: string;
  is_default?: boolean;
}

/** One enriched server-cart line (prices recomputed by the backend). */
export interface ServerCartItem {
  item_id: string;
  product_id: string;
  slug: string;
  name: string;
  sku: string;
  image: string | null;
  variant_id: string | null;
  variant_name: string | null;
  unit_price: number;
  quantity: number;
  line_total: number;
  available_stock: number | null;
  is_available: boolean;
}

export interface ServerCart {
  id: string | null;
  items: ServerCartItem[];
  coupon_code: string | null;
  coupon_discount: number | null;
  subtotal: number;
  item_count: number;
}

export interface WishlistData {
  product_ids: string[];
  items: import("@/types/product").Product[];
}

export interface Pricing {
  subtotal: number;
  discount: number;
  shippingCost: number;
  tax: number;
  total: number;
  currency: string;
}

export interface OrderItem {
  product_id: string;
  variant_id: string | null;
  name: string;
  sku: string;
  image: string | null;
  variant_name: string | null;
  unit_price: number;
  quantity: number;
  line_total: number;
}

export interface OrderCoupon {
  code: string;
  discount_amount: number;
}

/** Order address snapshot — the Rust struct serializes camelCase. */
export interface ShippingAddress {
  fullName: string;
  phone: string;
  addressLine1: string;
  addressLine2?: string | null;
  city: string;
  state: string;
  postalCode: string;
  country: string;
}

export interface StatusHistoryEntry {
  status: string;
  note: string;
  created_at: string;
}

export interface Order {
  id: string;
  order_number: string;
  items: OrderItem[];
  pricing: Pricing;
  coupon: OrderCoupon | null;
  shipping_address: ShippingAddress;
  payment_method: string;
  payment_status: string;
  order_status: string;
  customer_note: string | null;
  status_history: StatusHistoryEntry[];
  created_at: string;
  updated_at: string;
}

export interface CreateOrderResult {
  order: Order;
  payment_id: string;
  client_secret: string | null;
}

export interface PreviewLine {
  product_id: string;
  variant_id: string | null;
  name: string;
  sku: string;
  image: string | null;
  variant_name: string | null;
  unit_price: number;
  quantity: number;
  line_total: number;
}

export interface OrderPreview {
  items: PreviewLine[];
  pricing: Pricing;
  shipping_address: ShippingAddress;
  coupon_code: string | null;
}

export interface OrderTracking {
  order_id: string;
  order_number: string;
  order_status: string;
  payment_status: string;
  timeline: StatusHistoryEntry[];
}

/** Address selection sent to preview/create: exactly one of the two. */
export type AddressSelection =
  | { address_id: string }
  | { shipping_address: AddressInput };
