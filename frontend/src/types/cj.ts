/**
 * CJ Dropshipping integration shapes (admin only) — mirrors the
 * Rust backend's normalized CJ DTOs (backend/src/modules/cj/dto.rs).
 * Money is integer USD cents. The CJ API key itself never appears
 * here: the connection state carries only a masked tail.
 */

export interface CjSettings {
  configured: boolean;
  masked: string | null;
}

export interface CjSearchItem {
  cj_product_id: string;
  name: string;
  sku: string;
  image: string | null;
  cost_cents: number;
  /** Selling price if imported now: CJ cost + 50%. */
  sell_price_cents: number;
  stock: number;
  /** Cartznz product id when this CJ product is already imported. */
  imported_product_id: string | null;
}

/** One node of CJ's 3-level category tree. Ids may be null on the
 * upper levels; only nodes with an id can filter a search. */
export interface CjCategoryNode {
  id: string | null;
  name: string;
  children: CjCategoryNode[];
}

export interface CjWarehouse {
  id: string | null;
  name: string;
  area_en: string | null;
  country_code: string | null;
  disabled: boolean;
}

/** Stock of one variant in one CJ warehouse. */
export interface CjStockRow {
  warehouse_name: string | null;
  country_code: string | null;
  total: number;
  cj_inventory: number;
  factory_inventory: number;
  verified: boolean | null;
}

export interface CjVariantStock {
  cj_variant_id: string;
  sku: string;
  name: string;
  /** Total across all warehouses. */
  total: number;
  warehouses: CjStockRow[];
}

/** Live CJ stock for one imported product (one backend call). */
export interface CjProductStock {
  product_id: string;
  cj_product_id: string;
  name: string;
  total: number;
  variants: CjVariantStock[];
}

// ---------------------------------------------------------------------------
// Order fulfillment (Batch B)
// ---------------------------------------------------------------------------

/** One CJ shipping option for an order. Money is integer cents;
 * `total_postage_cents` is what the store actually pays CJ. */
export interface CjFreightQuote {
  logistics_name: string;
  price_cents: number;
  taxes_cents: number;
  total_postage_cents: number;
  /** CJ's delivery-time text, e.g. "7-12 days". */
  aging: string | null;
}

/** CJ wallet balance, integer cents. */
export interface CjBalance {
  amount_cents: number;
  no_withdrawal_cents: number;
  freeze_cents: number;
}

export type CjFulfillmentStatus =
  | "not_sent"
  | "created"
  | "confirmed"
  | "paid"
  | "processing"
  | "shipped"
  | "delivered"
  | "cancelled"
  | "failed";

/** One order's CJ fulfillment record. */
export interface CjFulfillment {
  order_id: string;
  cj_order_id: string | null;
  cj_order_code: string | null;
  status: CjFulfillmentStatus;
  logistics_name: string | null;
  freight_cents: number;
  cj_total_cents: number | null;
  tracking_number: string | null;
  sandbox: boolean;
  last_error: string | null;
  last_synced_at: string | null;
  created_at: string;
  updated_at: string;
}

/** The fulfillment panel's initial payload. `balance` is null when
 * CJ is not connected or the live lookup failed. */
export interface CjFulfillmentView {
  configured: boolean;
  has_cj_items: boolean;
  fulfillment: CjFulfillment | null;
  balance: CjBalance | null;
}

export interface CjSyncItemResult {
  product_id: string;
  name: string;
  success: boolean;
  message: string;
}

export interface CjSyncAllResult {
  total: number;
  succeeded: number;
  failed: number;
  results: CjSyncItemResult[];
}
