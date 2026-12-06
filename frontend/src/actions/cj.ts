"use server";

/**
 * CJ Dropshipping Server Actions (admin only).
 *
 * BFF pattern, like every other action module: the browser talks
 * only to this Next.js server, which forwards the admin's cookies
 * to the Rust backend. The CJ API key passes through exactly once —
 * from the admin's form into the backend, which stores it encrypted
 * — and is never logged, returned, or put in a URL.
 */
import { backend, runAction } from "@/server/backend";
import type { Product } from "@/types/product";
import type {
  CjCategoryNode,
  CjFreightQuote,
  CjFulfillment,
  CjFulfillmentView,
  CjProductStock,
  CjSearchItem,
  CjSettings,
  CjSyncAllResult,
  CjWarehouse,
} from "@/types/cj";

export async function getCjSettingsAction() {
  return runAction(() => backend.get<CjSettings>("/admin/cj/settings"));
}

export async function updateCjSettingsAction(apiKey: string) {
  return runAction(() =>
    backend.put<CjSettings>("/admin/cj/settings", { api_key: apiKey }),
  );
}

export async function deleteCjSettingsAction() {
  return runAction(() => backend.delete<CjSettings>("/admin/cj/settings"));
}

export async function cjSearchAction(params: {
  q?: string;
  page?: number;
  size?: number;
  category_id?: string;
}) {
  const query = new URLSearchParams();
  if (params.q) query.set("q", params.q);
  if (params.page) query.set("page", String(params.page));
  if (params.size) query.set("size", String(params.size));
  if (params.category_id) query.set("category_id", params.category_id);
  const qs = query.toString();
  return runAction(() =>
    backend.get<CjSearchItem[]>(`/admin/cj/search${qs ? `?${qs}` : ""}`),
  );
}

export async function getCjCategoriesAction() {
  return runAction(() =>
    backend.get<CjCategoryNode[]>("/admin/cj/categories"),
  );
}

export async function getCjWarehousesAction() {
  return runAction(() => backend.get<CjWarehouse[]>("/admin/cj/warehouses"));
}

export async function getCjProductStockAction(productId: string) {
  return runAction(() =>
    backend.get<CjProductStock>(`/admin/cj/products/${productId}/stock`),
  );
}

export async function cjImportAction(input: {
  cj_product_id: string;
  category_id: string;
}) {
  return runAction(() => backend.post<Product>("/admin/cj/import", input));
}

export async function cjSyncAllAction() {
  return runAction(() => backend.post<CjSyncAllResult>("/admin/cj/sync-all"));
}

// ---------------------------------------------------------------------------
// Order fulfillment (Batch B) — admin clicks only. Creating a CJ
// order and paying it (real CJ balance) happen exclusively through
// these actions from the admin order detail page.
// ---------------------------------------------------------------------------

export async function getCjFulfillmentAction(orderId: string) {
  return runAction(() =>
    backend.get<CjFulfillmentView>(`/admin/cj/orders/${orderId}`),
  );
}

export async function cjFreightQuotesAction(
  orderId: string,
  startCountryCode?: string,
) {
  return runAction(() =>
    backend.post<CjFreightQuote[]>(`/admin/cj/orders/${orderId}/freight`, {
      start_country_code: startCountryCode,
    }),
  );
}

export async function cjCreateOrderAction(
  orderId: string,
  input: { logistics_name: string; sandbox: boolean; freight_cents?: number },
) {
  return runAction(() =>
    backend.post<CjFulfillment>(`/admin/cj/orders/${orderId}/create`, input),
  );
}

export async function cjConfirmPayAction(orderId: string) {
  return runAction(() =>
    backend.post<CjFulfillment>(`/admin/cj/orders/${orderId}/confirm-pay`),
  );
}

export async function cjSyncFulfillmentAction(orderId: string) {
  return runAction(() =>
    backend.post<CjFulfillment>(`/admin/cj/orders/${orderId}/sync`),
  );
}

export async function cjCancelFulfillmentAction(orderId: string) {
  return runAction(() =>
    backend.post<CjFulfillment>(`/admin/cj/orders/${orderId}/cancel`),
  );
}
