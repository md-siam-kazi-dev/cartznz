/** Product types mirror the Rust API DTOs. Money is integer USD cents. */
export type ProductStatus = "draft" | "published" | "archived";

export interface ProductImage {
  url: string;
  alt: string;
  is_primary: boolean;
}

export interface Product {
  id: string;
  name: string;
  slug: string;
  sku: string;
  description: string;
  category_id: string;
  images: ProductImage[];
  /** Price in USD cents. */
  price: number;
  /** Optional compare-at price in USD cents. */
  sale_price: number | null;
  stock_quantity: number;
  rating_average: number;
  review_count: number;
  status: ProductStatus;
  featured: boolean;
  created_at: string;
  updated_at: string;
}

export interface ProductListParams {
  page?: number;
  limit?: number;
  category?: string;
  search?: string;
  sort?: "newest" | "price_asc" | "price_desc" | "best_selling" | "highest_rated";
}
