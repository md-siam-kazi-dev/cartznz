import { apiClient } from "@/services/api-client";
import type {
  Category,
  CreateCategoryInput,
  UpdateCategoryInput,
} from "@/types/product";

/** Category endpoints — PRD section 9.3, Phase 3. */
export const categoryService = {
  /** Public list: active categories only. */
  list: () => apiClient.get<Category[]>("/categories"),
  bySlug: (slug: string) => apiClient.get<Category>(`/categories/${slug}`),

  // Admin (cookie auth; the backend enforces the admin role) -----------
  adminList: () => apiClient.get<Category[]>("/admin/categories"),
  adminCreate: (input: CreateCategoryInput) =>
    apiClient.post<Category>("/admin/categories", input),
  adminUpdate: (id: string, input: UpdateCategoryInput) =>
    apiClient.patch<Category>(`/admin/categories/${id}`, input),
  adminDelete: (id: string) => apiClient.delete<null>(`/admin/categories/${id}`),
};
