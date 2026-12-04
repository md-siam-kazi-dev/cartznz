import { apiClient } from "@/services/api-client";
import type { Paginated } from "@/types/api";
import type {
  AdjustInventoryInput,
  AdjustInventoryResult,
  AdminProductListParams,
  CreateProductInput,
  LowStockEntry,
  Product,
  ProductListParams,
  ProductStatus,
  UpdateProductInput,
  UploadSignature,
} from "@/types/product";

function toQuery(params: object): string {
  const query = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== null) query.set(key, String(value));
  }
  const qs = query.toString();
  return qs ? `?${qs}` : "";
}

/** Product endpoints — PRD sections 9.2/9.3, Phase 3. */
export const productService = {
  list: (params: ProductListParams = {}) =>
    apiClient.get<Paginated<Product>>(`/products${toQuery(params)}`),
  bySlug: (slug: string) => apiClient.get<Product>(`/products/${slug}`),
  featured: () => apiClient.get<Product[]>("/products/featured"),
  bestSelling: () => apiClient.get<Product[]>("/products/best-selling"),
  related: (slug: string) =>
    apiClient.get<Product[]>(`/products/${slug}/related`),

  // Admin (cookie auth; the backend enforces the admin role) -----------
  adminList: (params: AdminProductListParams = {}) =>
    apiClient.get<Paginated<Product>>(`/admin/products${toQuery(params)}`),
  adminGet: (id: string) => apiClient.get<Product>(`/admin/products/${id}`),
  adminCreate: (input: CreateProductInput) =>
    apiClient.post<Product>("/admin/products", input),
  adminUpdate: (id: string, input: UpdateProductInput) =>
    apiClient.patch<Product>(`/admin/products/${id}`, input),
  /** DELETE archives the product; it is never hard-deleted. */
  adminArchive: (id: string) => apiClient.delete<Product>(`/admin/products/${id}`),
  adminSetStatus: (id: string, status: ProductStatus) =>
    apiClient.patch<Product>(`/admin/products/${id}/status`, { status }),
  adjustInventory: (id: string, input: AdjustInventoryInput) =>
    apiClient.post<AdjustInventoryResult>(
      `/admin/products/${id}/inventory/adjust`,
      input,
    ),
  lowStock: () => apiClient.get<LowStockEntry[]>("/admin/inventory/low-stock"),
  uploadSignature: () =>
    apiClient.post<UploadSignature>("/admin/products/images/upload-signature"),
};
