import { apiClient } from "@/services/api-client";
import type { Paginated } from "@/types/api";
import type { Product, ProductListParams } from "@/types/product";

/** Product endpoints — PRD section 9.2. Implemented in Phase 3. */
export const productService = {
  list: (params: ProductListParams = {}) => {
    const query = new URLSearchParams();
    for (const [key, value] of Object.entries(params)) {
      if (value !== undefined) query.set(key, String(value));
    }
    const qs = query.toString();
    return apiClient.get<Paginated<Product>>(`/products${qs ? `?${qs}` : ""}`);
  },
  bySlug: (slug: string) => apiClient.get<Product>(`/products/${slug}`),
  featured: () => apiClient.get<Product[]>("/products/featured"),
  bestSelling: () => apiClient.get<Product[]>("/products/best-selling"),
};
