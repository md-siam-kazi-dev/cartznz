"use server";

/**
 * Analytics Server Actions (Phase 6, admin only). CSV export is NOT an
 * action — downloads need a real HTTP response, so exports go through
 * the Route Handler at /api/exports/[type] instead (see
 * src/services/analytics.service.ts).
 */
import { backend, runAction } from "@/server/backend";
import type {
  CartsReport,
  CouponsReport,
  CustomersReport,
  Granularity,
  InventoryReport,
  ProductsReport,
  RangeParams,
  SalesReport,
} from "@/types/analytics";

function rangeQuery(range: RangeParams): string {
  return `from=${range.from}&to=${range.to}`;
}

export async function analyticsSalesAction(
  range: RangeParams,
  granularity: Granularity,
) {
  return runAction(() =>
    backend.get<SalesReport>(
      `/admin/analytics/sales?${rangeQuery(range)}&granularity=${granularity}`,
    ),
  );
}

export async function analyticsProductsAction(
  range: RangeParams,
  limit = 50,
) {
  return runAction(() =>
    backend.get<ProductsReport>(
      `/admin/analytics/products?${rangeQuery(range)}&limit=${limit}`,
    ),
  );
}

export async function analyticsCustomersAction(range: RangeParams) {
  return runAction(() =>
    backend.get<CustomersReport>(
      `/admin/analytics/customers?${rangeQuery(range)}`,
    ),
  );
}

export async function analyticsInventoryAction(deadStockDays = 90) {
  return runAction(() =>
    backend.get<InventoryReport>(
      `/admin/analytics/inventory?dead_stock_days=${deadStockDays}`,
    ),
  );
}

export async function analyticsCouponsAction(range: RangeParams) {
  return runAction(() =>
    backend.get<CouponsReport>(
      `/admin/analytics/coupons?${rangeQuery(range)}`,
    ),
  );
}

export async function analyticsCartsAction() {
  return runAction(() => backend.get<CartsReport>(`/admin/analytics/carts`));
}
