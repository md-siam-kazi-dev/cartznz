import {
  adjustInventoryAction,
  adminArchiveProductAction,
  adminCreateProductAction,
  adminGetProductAction,
  adminListProductsAction,
  adminSetProductStatusAction,
  adminUpdateProductAction,
  bestSellingProductsAction,
  featuredProductsAction,
  getProductBySlugAction,
  listProductsAction,
  lowStockAction,
  relatedProductsAction,
  uploadProductImageAction,
  uploadSignatureAction,
} from "@/actions/catalog";
import { unwrap } from "@/lib/api-error";
import type {
  AdjustInventoryInput,
  AdminProductListParams,
  CreateProductInput,
  ProductListParams,
  ProductStatus,
  UpdateProductInput,
  UploadProductImageInput,
} from "@/types/product";

/**
 * Product service — facade over the catalog Server Actions
 * (src/actions/catalog.ts). Product endpoints — PRD sections 9.2/9.3,
 * Phase 3.
 */
export const productService = {
  list: async (params: ProductListParams = {}) =>
    unwrap(await listProductsAction(params)),
  bySlug: async (slug: string) => unwrap(await getProductBySlugAction(slug)),
  featured: async () => unwrap(await featuredProductsAction()),
  bestSelling: async () => unwrap(await bestSellingProductsAction()),
  related: async (slug: string) => unwrap(await relatedProductsAction(slug)),

  // Admin (cookie auth; the backend enforces the admin role) -----------
  adminList: async (params: AdminProductListParams = {}) =>
    unwrap(await adminListProductsAction(params)),
  adminGet: async (id: string) => unwrap(await adminGetProductAction(id)),
  adminCreate: async (input: CreateProductInput) =>
    unwrap(await adminCreateProductAction(input)),
  adminUpdate: async (id: string, input: UpdateProductInput) =>
    unwrap(await adminUpdateProductAction(id, input)),
  /** DELETE archives the product; it is never hard-deleted. */
  adminArchive: async (id: string) =>
    unwrap(await adminArchiveProductAction(id)),
  adminSetStatus: async (id: string, status: ProductStatus) =>
    unwrap(await adminSetProductStatusAction(id, status)),
  adjustInventory: async (id: string, input: AdjustInventoryInput) =>
    unwrap(await adjustInventoryAction(id, input)),
  lowStock: async () => unwrap(await lowStockAction()),
  uploadSignature: async () => unwrap(await uploadSignatureAction()),
  /** Upload an image file (base64) via the backend to ImgBB. */
  uploadImage: async (input: UploadProductImageInput) =>
    unwrap(await uploadProductImageAction(input)),
};
