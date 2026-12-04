import { API_BASE_URL, apiClient } from "@/services/api-client";
import type {
  CartsReport,
  CouponsReport,
  CustomersReport,
  ExportType,
  Granularity,
  InventoryReport,
  ProductsReport,
  RangeParams,
  SalesReport,
} from "@/types/analytics";

function rangeQuery(range: RangeParams): string {
  return `from=${range.from}&to=${range.to}`;
}

/** Phase 6 analytics endpoints (admin only, authorized by the backend). */
export const analyticsService = {
  sales: (range: RangeParams, granularity: Granularity) =>
    apiClient.get<SalesReport>(
      `/admin/analytics/sales?${rangeQuery(range)}&granularity=${granularity}`,
    ),

  products: (range: RangeParams, limit = 50) =>
    apiClient.get<ProductsReport>(
      `/admin/analytics/products?${rangeQuery(range)}&limit=${limit}`,
    ),

  customers: (range: RangeParams) =>
    apiClient.get<CustomersReport>(
      `/admin/analytics/customers?${rangeQuery(range)}`,
    ),

  inventory: (deadStockDays = 90) =>
    apiClient.get<InventoryReport>(
      `/admin/analytics/inventory?dead_stock_days=${deadStockDays}`,
    ),

  coupons: (range: RangeParams) =>
    apiClient.get<CouponsReport>(
      `/admin/analytics/coupons?${rangeQuery(range)}`,
    ),

  carts: () => apiClient.get<CartsReport>(`/admin/analytics/carts`),
};

/**
 * Download a CSV export. The apiClient only speaks JSON, so this uses
 * fetch directly with the same cookie credentials and a single
 * refresh-and-retry on 401, mirroring the apiClient behaviour.
 */
export async function downloadAnalyticsCsv(
  type: ExportType,
  range: RangeParams,
  granularity?: Granularity,
): Promise<void> {
  const params = new URLSearchParams({
    type,
    from: range.from,
    to: range.to,
  });
  if (type === "sales" && granularity) {
    params.set("granularity", granularity);
  }
  const path = `/admin/analytics/export?${params.toString()}`;

  let response = await fetch(`${API_BASE_URL}${path}`, {
    credentials: "include",
  });
  if (response.status === 401) {
    const refreshed = await fetch(`${API_BASE_URL}/auth/refresh`, {
      method: "POST",
      credentials: "include",
    }).catch(() => null);
    if (refreshed?.ok) {
      response = await fetch(`${API_BASE_URL}${path}`, {
        credentials: "include",
      });
    }
  }
  if (!response.ok) {
    throw new Error(`Export failed with status ${response.status}`);
  }

  const disposition = response.headers.get("Content-Disposition") ?? "";
  const filename =
    disposition.match(/filename="([^"]+)"/)?.[1] ?? `cartznz-${type}.csv`;
  const blob = await response.blob();
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  anchor.remove();
  URL.revokeObjectURL(url);
}
