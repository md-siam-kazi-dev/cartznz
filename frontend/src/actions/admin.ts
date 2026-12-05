"use server";

/** Admin dashboard + operations Server Actions (Phase 5). The backend
 *  enforces the admin role on every one of these endpoints. */
import { backend, runAction } from "@/server/backend";
import type { Paginated } from "@/types/api";
import type {
  AdminCustomerDetail,
  AdminCustomerListItem,
  AdminOrderDetail,
  AdminOrderListItem,
  Coupon,
  CouponInput,
  DashboardOverview,
  LowStockRow,
  RefundResult,
  StoreSettings,
} from "@/types/admin";
import type { InventoryMovement } from "@/types/product";

function toQuery(params: object): string {
  const query = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== null && value !== "") {
      query.set(key, String(value));
    }
  }
  const qs = query.toString();
  return qs ? `?${qs}` : "";
}

export async function adminOverviewAction(days: number) {
  return runAction(() =>
    backend.get<DashboardOverview>(`/admin/dashboard/overview?days=${days}`),
  );
}

// Orders -------------------------------------------------------------------

export async function adminListOrdersAction(params: {
  q?: string;
  order_status?: string;
  payment_status?: string;
  from?: string;
  to?: string;
  page?: number;
  limit?: number;
}) {
  return runAction(() =>
    backend.get<Paginated<AdminOrderListItem>>(
      `/admin/orders${toQuery(params)}`,
    ),
  );
}

export async function adminGetOrderAction(id: string) {
  return runAction(() =>
    backend.get<AdminOrderDetail>(`/admin/orders/${id}`),
  );
}

export async function adminUpdateOrderStatusAction(
  id: string,
  input: {
    status: string;
    note?: string;
    tracking?: {
      provider?: string;
      tracking_number?: string;
      tracking_url?: string;
    };
  },
) {
  return runAction(() =>
    backend.patch<AdminOrderDetail>(`/admin/orders/${id}/status`, input),
  );
}

export async function adminUpdateOrderNotesAction(
  id: string,
  adminNote: string | null,
) {
  return runAction(() =>
    backend.patch<AdminOrderDetail>(`/admin/orders/${id}/notes`, {
      admin_note: adminNote,
    }),
  );
}

export async function adminRefundOrderAction(
  id: string,
  input: { amount_cents?: number; restock?: boolean; reason?: string },
) {
  return runAction(() =>
    backend.post<RefundResult>(`/admin/orders/${id}/refund`, input),
  );
}

// Customers ------------------------------------------------------------------

export async function adminListCustomersAction(params: {
  q?: string;
  is_active?: boolean;
  page?: number;
  limit?: number;
}) {
  return runAction(() =>
    backend.get<Paginated<AdminCustomerListItem>>(
      `/admin/customers${toQuery(params)}`,
    ),
  );
}

export async function adminGetCustomerAction(id: string, page = 1) {
  return runAction(() =>
    backend.get<AdminCustomerDetail>(
      `/admin/customers/${id}?page=${page}&limit=10`,
    ),
  );
}

export async function adminSetCustomerStatusAction(
  id: string,
  isActive: boolean,
) {
  return runAction(() =>
    backend.patch<AdminCustomerListItem>(`/admin/customers/${id}/status`, {
      is_active: isActive,
    }),
  );
}

// Coupons --------------------------------------------------------------------

export async function adminListCouponsAction(params: {
  q?: string;
  is_active?: boolean;
  page?: number;
  limit?: number;
}) {
  return runAction(() =>
    backend.get<Paginated<Coupon>>(`/admin/coupons${toQuery(params)}`),
  );
}

export async function adminCreateCouponAction(input: CouponInput) {
  return runAction(() => backend.post<Coupon>("/admin/coupons", input));
}

export async function adminUpdateCouponAction(
  id: string,
  input: Partial<CouponInput>,
) {
  return runAction(() =>
    backend.patch<Coupon>(`/admin/coupons/${id}`, input),
  );
}

export async function adminDeleteCouponAction(id: string) {
  return runAction(() =>
    backend.delete<{ deleted: boolean }>(`/admin/coupons/${id}`),
  );
}

// Settings -------------------------------------------------------------------

export async function getSettingsAction() {
  return runAction(() => backend.get<StoreSettings>("/admin/settings"));
}

export async function updateSettingsAction(input: StoreSettings) {
  return runAction(() => backend.put<StoreSettings>("/admin/settings", input));
}

// Inventory ------------------------------------------------------------------

export async function adminListInventoryAction(params: {
  q?: string;
  low_stock_only?: boolean;
}) {
  return runAction(() =>
    backend.get<LowStockRow[]>(`/admin/inventory${toQuery(params)}`),
  );
}

export async function adminListMovementsAction(params: {
  product_id?: string;
  page?: number;
  limit?: number;
}) {
  return runAction(() =>
    backend.get<Paginated<InventoryMovement>>(
      `/admin/inventory/movements${toQuery(params)}`,
    ),
  );
}
