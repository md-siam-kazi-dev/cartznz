/** Product & category types mirror the Rust API DTOs (Phase 3).
 *  Money is always integer USD cents; currency is always "USD". */
export type ProductStatus = "draft" | "active" | "archived";

export interface ProductImage {
  url: string;
  alt: string;
  is_primary: boolean;
  sort_order: number;
}

export interface Inventory {
  quantity: number;
  reserved: number;
  track_inventory: boolean;
  low_stock_threshold: number;
}

export interface ProductVariant {
  id: string;
  sku: string;
  name: string;
  attributes: Record<string, string>;
  price: number;
  compare_at_price: number | null;
  inventory: Inventory;
  is_active: boolean;
}

export interface ProductSeo {
  title: string;
  description: string;
  keywords: string[];
}

export interface ProductRating {
  average: number;
  count: number;
}

export interface Product {
  id: string;
  name: string;
  slug: string;
  description: string;
  short_description: string;
  category_id: string;
  sku: string;
  images: ProductImage[];
  /** Price in USD cents. */
  price: number;
  /** Original price in USD cents when on sale, otherwise null. */
  compare_at_price: number | null;
  currency: "USD";
  has_variants: boolean;
  variants: ProductVariant[];
  inventory: Inventory;
  attributes: Record<string, string>;
  tags: string[];
  status: ProductStatus;
  is_featured: boolean;
  seo: ProductSeo;
  rating: ProductRating;
  created_at: string;
  updated_at: string;
}

export interface Category {
  id: string;
  name: string;
  slug: string;
  description: string | null;
  image: string | null;
  parent_id: string | null;
  is_active: boolean;
  sort_order: number;
  created_at: string;
  updated_at: string;
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

export function availableOf(inv: Inventory): number {
  return inv.quantity - inv.reserved;
}

/** Purchasable quantity for a product (or one of its variants). */
export function availableQuantity(
  product: Product,
  variant?: ProductVariant | null,
): number {
  if (variant) {
    return variant.inventory.track_inventory
      ? availableOf(variant.inventory)
      : Number.POSITIVE_INFINITY;
  }
  if (product.has_variants) {
    return product.variants
      .filter((v) => v.is_active)
      .reduce(
        (sum, v) =>
          sum +
          (v.inventory.track_inventory
            ? Math.max(0, availableOf(v.inventory))
            : Number.POSITIVE_INFINITY),
        0,
      );
  }
  return product.inventory.track_inventory
    ? availableOf(product.inventory)
    : Number.POSITIVE_INFINITY;
}

export function isInStock(
  product: Product,
  variant?: ProductVariant | null,
): boolean {
  return availableQuantity(product, variant) > 0;
}

export function isLowStock(
  product: Product,
  variant?: ProductVariant | null,
): boolean {
  if (!variant && product.has_variants) {
    return product.variants.some(
      (v) => v.is_active && isLowStock(product, v),
    );
  }
  const inv = variant ? variant.inventory : product.inventory;
  if (!inv.track_inventory) return false;
  const available = availableOf(inv);
  return available > 0 && available <= inv.low_stock_threshold;
}

/** Whole-percent discount of price vs compare_at_price, or null. */
export function discountPercent(
  price: number,
  compareAtPrice: number | null,
): number | null {
  if (compareAtPrice == null || compareAtPrice <= price || compareAtPrice <= 0) {
    return null;
  }
  return Math.round(((compareAtPrice - price) * 100) / compareAtPrice);
}

export type ProductSort =
  | "newest"
  | "price_asc"
  | "price_desc"
  | "best_selling"
  | "highest_rated"
  | "recommended";

export interface ProductListParams {
  page?: number;
  limit?: number;
  q?: string;
  category?: string;
  minPrice?: number;
  maxPrice?: number;
  availability?: "in_stock" | "out_of_stock";
  minRating?: number;
  onSale?: boolean;
  featured?: boolean;
  sort?: ProductSort;
}

export interface AdminProductListParams extends ProductListParams {
  status?: ProductStatus;
}

// ---------------------------------------------------------------------------
// Write payloads (admin)
// ---------------------------------------------------------------------------

export interface ProductImageInput {
  url: string;
  alt: string;
  is_primary: boolean;
  sort_order: number;
}

export interface VariantInput {
  id?: string;
  sku: string;
  name: string;
  attributes: Record<string, string>;
  price: number;
  compare_at_price: number | null;
  inventory: Inventory;
  is_active: boolean;
}

export interface CreateProductInput {
  name: string;
  slug?: string;
  description: string;
  short_description: string;
  category_id: string;
  sku: string;
  images: ProductImageInput[];
  price: number;
  compare_at_price: number | null;
  variants: VariantInput[];
  inventory: Inventory;
  attributes: Record<string, string>;
  tags: string[];
  status?: ProductStatus;
  is_featured: boolean;
  seo: ProductSeo;
}

export type UpdateProductInput = Partial<
  Omit<CreateProductInput, "status">
> & {
  status?: ProductStatus;
  clear_compare_at_price?: boolean;
};

export interface CreateCategoryInput {
  name: string;
  slug?: string;
  description?: string | null;
  image?: string | null;
  parent_id?: string | null;
  is_active?: boolean;
  sort_order?: number;
}

export type UpdateCategoryInput = Partial<CreateCategoryInput> & {
  clear_parent?: boolean;
};

export interface InventoryMovement {
  id: string;
  product_id: string;
  variant_id: string | null;
  type: string;
  quantity: number;
  previous_quantity: number;
  new_quantity: number;
  reason: string;
  created_by: string;
  created_at: string;
}

export interface AdjustInventoryInput {
  variant_id?: string;
  delta?: number;
  new_quantity?: number;
  reason: string;
}

export interface AdjustInventoryResult {
  movement: InventoryMovement;
  product_id: string;
  variant_id: string | null;
  previous_quantity: number;
  new_quantity: number;
}

export interface LowStockEntry {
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

export interface UploadSignature {
  provider: string;
  cloud_name: string;
  api_key: string;
  timestamp: number;
  signature: string;
  folder: string;
}

/** Input for the ImgBB upload action: the file as base64 (a data URL
 *  from FileReader is accepted as-is; the backend strips the prefix). */
export interface UploadProductImageInput {
  filename: string;
  data_base64: string;
}

/** Hosted image URLs returned by POST /admin/products/images/upload. */
export interface UploadedImage {
  url: string;
  displayUrl: string;
  deleteUrl: string;
}
