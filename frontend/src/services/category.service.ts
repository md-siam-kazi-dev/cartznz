import {
  adminCreateCategoryAction,
  adminDeleteCategoryAction,
  adminListCategoriesAction,
  adminUpdateCategoryAction,
  getCategoryBySlugAction,
  listCategoriesAction,
} from "@/actions/catalog";
import { unwrap } from "@/lib/api-error";
import type {
  CreateCategoryInput,
  UpdateCategoryInput,
} from "@/types/product";

/**
 * Category service — facade over the catalog Server Actions
 * (src/actions/catalog.ts). Category endpoints — PRD section 9.3,
 * Phase 3.
 */
export const categoryService = {
  /** Public list: active categories only. */
  list: async () => unwrap(await listCategoriesAction()),
  bySlug: async (slug: string) => unwrap(await getCategoryBySlugAction(slug)),

  // Admin (cookie auth; the backend enforces the admin role) -----------
  adminList: async () => unwrap(await adminListCategoriesAction()),
  adminCreate: async (input: CreateCategoryInput) =>
    unwrap(await adminCreateCategoryAction(input)),
  adminUpdate: async (id: string, input: UpdateCategoryInput) =>
    unwrap(await adminUpdateCategoryAction(id, input)),
  adminDelete: async (id: string) =>
    unwrap(await adminDeleteCategoryAction(id)),
};
