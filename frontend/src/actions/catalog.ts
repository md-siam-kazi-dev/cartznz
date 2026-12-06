"use server";

/**
 * Catalog Server Actions (products + categories, public and admin).
 * Public reads that happen in Server Components could call the
 * server-only backend client directly; routing them through actions too
 * keeps one code path for client components and RSC alike.
 */
import { backend, runAction } from "@/server/backend";
import type { Paginated } from "@/types/api";
import type {
  AdjustInventoryInput,
  AdjustInventoryResult,
  AdminProductListParams,
  Category,
  CreateCategoryInput,
  CreateProductInput,
  LowStockEntry,
  Product,
  ProductListParams,
  ProductStatus,
  UpdateCategoryInput,
  UpdateProductInput,
  UploadedImage,
  UploadProductImageInput,
  UploadSignature,
} from "@/types/product";

function toQuery(params: object, skipEmpty = false): string {
  const query = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value === undefined || value === null) continue;
    if (skipEmpty && value === "") continue;
    query.set(key, String(value));
  }
  const qs = query.toString();
  return qs ? `?${qs}` : "";
}

// Products — public ------------------------------------------------------

export async function listProductsAction(params: ProductListParams = {}) {
  return runAction(() =>
    backend.get<Paginated<Product>>(`/products${toQuery(params)}`),
  );
}

export async function getProductBySlugAction(slug: string) {
  return runAction(() => backend.get<Product>(`/products/${slug}`));
}

export async function featuredProductsAction() {
  return runAction(() => backend.get<Product[]>("/products/featured"));
}

export async function bestSellingProductsAction() {
  return runAction(() => backend.get<Product[]>("/products/best-selling"));
}

export async function relatedProductsAction(slug: string) {
  return runAction(() =>
    backend.get<Product[]>(`/products/${slug}/related`),
  );
}

// Products — admin ---------------------------------------------------------

export async function adminListProductsAction(
  params: AdminProductListParams = {},
) {
  return runAction(() =>
    backend.get<Paginated<Product>>(`/admin/products${toQuery(params)}`),
  );
}

export async function adminGetProductAction(id: string) {
  return runAction(() => backend.get<Product>(`/admin/products/${id}`));
}

export async function adminCreateProductAction(input: CreateProductInput) {
  return runAction(() => backend.post<Product>("/admin/products", input));
}

export async function adminUpdateProductAction(
  id: string,
  input: UpdateProductInput,
) {
  return runAction(() =>
    backend.patch<Product>(`/admin/products/${id}`, input),
  );
}

/** DELETE archives the product; it is never hard-deleted. */
export async function adminArchiveProductAction(id: string) {
  return runAction(() => backend.delete<Product>(`/admin/products/${id}`));
}

export async function adminSetProductStatusAction(
  id: string,
  status: ProductStatus,
) {
  return runAction(() =>
    backend.patch<Product>(`/admin/products/${id}/status`, { status }),
  );
}

export async function adjustInventoryAction(
  id: string,
  input: AdjustInventoryInput,
) {
  return runAction(() =>
    backend.post<AdjustInventoryResult>(
      `/admin/products/${id}/inventory/adjust`,
      input,
    ),
  );
}

export async function lowStockAction() {
  return runAction(() =>
    backend.get<LowStockEntry[]>("/admin/inventory/low-stock"),
  );
}

/**
 * Cloudinary upload signature. Only the SIGNATURE comes from our backend
 * (via this action); the file upload itself goes browser→Cloudinary
 * directly and never touches the backend, so it does not expose the
 * backend URL.
 */
export async function uploadSignatureAction() {
  return runAction(() =>
    backend.post<UploadSignature>("/admin/products/images/upload-signature"),
  );
}

/**
 * ImgBB image upload. Unlike the Cloudinary signature flow, the file
 * itself (as base64) passes through this action to our backend, which
 * holds the ImgBB API key server-side and returns the hosted URL —
 * the key never reaches the browser.
 */
export async function uploadProductImageAction(
  input: UploadProductImageInput,
) {
  return runAction(() =>
    backend.post<UploadedImage>("/admin/products/images/upload", input),
  );
}

// Categories ---------------------------------------------------------------

export async function listCategoriesAction() {
  return runAction(() => backend.get<Category[]>("/categories"));
}

export async function getCategoryBySlugAction(slug: string) {
  return runAction(() => backend.get<Category>(`/categories/${slug}`));
}

export async function adminListCategoriesAction() {
  return runAction(() => backend.get<Category[]>("/admin/categories"));
}

export async function adminCreateCategoryAction(input: CreateCategoryInput) {
  return runAction(() => backend.post<Category>("/admin/categories", input));
}

export async function adminUpdateCategoryAction(
  id: string,
  input: UpdateCategoryInput,
) {
  return runAction(() =>
    backend.patch<Category>(`/admin/categories/${id}`, input),
  );
}

export async function adminDeleteCategoryAction(id: string) {
  return runAction(() => backend.delete<null>(`/admin/categories/${id}`));
}
