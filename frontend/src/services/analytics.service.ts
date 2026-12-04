import {
  analyticsCartsAction,
  analyticsCouponsAction,
  analyticsCustomersAction,
  analyticsInventoryAction,
  analyticsProductsAction,
  analyticsSalesAction,
} from "@/actions/analytics";
import { unwrap } from "@/lib/api-error";
import type {
  ExportType,
  Granularity,
  RangeParams,
} from "@/types/analytics";

/**
 * Analytics service — facade over the analytics Server Actions
 * (src/actions/analytics.ts). Phase 6 analytics endpoints (admin only,
 * authorized by the backend).
 */
export const analyticsService = {
  sales: async (range: RangeParams, granularity: Granularity) =>
    unwrap(await analyticsSalesAction(range, granularity)),

  products: async (range: RangeParams, limit = 50) =>
    unwrap(await analyticsProductsAction(range, limit)),

  customers: async (range: RangeParams) =>
    unwrap(await analyticsCustomersAction(range)),

  inventory: async (deadStockDays = 90) =>
    unwrap(await analyticsInventoryAction(deadStockDays)),

  coupons: async (range: RangeParams) =>
    unwrap(await analyticsCouponsAction(range)),

  carts: async () => unwrap(await analyticsCartsAction()),
};

/**
 * Download a CSV export.
 *
 * This is deliberately NOT a Server Action: actions return serialized
 * values and cannot stream a file download. Instead the browser hits
 * the Route Handler at /api/exports/[type] on this Next.js origin,
 * which calls the backend server-side (with cookie forwarding and
 * refresh-on-401) and streams the CSV back. The browser never sees the
 * backend URL — only this app's own /api route.
 */
export async function downloadAnalyticsCsv(
  type: ExportType,
  range: RangeParams,
  granularity?: Granularity,
): Promise<void> {
  const params = new URLSearchParams({
    from: range.from,
    to: range.to,
  });
  if (type === "sales" && granularity) {
    params.set("granularity", granularity);
  }

  const response = await fetch(`/api/exports/${type}?${params.toString()}`);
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
