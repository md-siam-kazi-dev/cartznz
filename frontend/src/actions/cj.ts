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
import type { CjSearchItem, CjSettings, CjSyncAllResult } from "@/types/cj";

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
}) {
  const query = new URLSearchParams();
  if (params.q) query.set("q", params.q);
  if (params.page) query.set("page", String(params.page));
  if (params.size) query.set("size", String(params.size));
  const qs = query.toString();
  return runAction(() =>
    backend.get<CjSearchItem[]>(`/admin/cj/search${qs ? `?${qs}` : ""}`),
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
