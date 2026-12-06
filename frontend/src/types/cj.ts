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
