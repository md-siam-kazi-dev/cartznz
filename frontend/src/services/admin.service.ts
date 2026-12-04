import { apiClient } from "@/services/api-client";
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

/** Admin dashboard + operations endpoints (Phase 5). */
export const adminService = {
  overview: (days: number) =>
    apiClient.get<DashboardOverview>(`/admin/dashboard/overview?days=${days}`),

  // Orders -------------------------------------------------------------
  listOrders: (params: {
    q?: string;
    order_status?: string;
    payment_status?: string;
    from?: string;
    to?: string;
    page?: number;
    limit?: number;
  }) => apiClient.get<Paginated<AdminOrderListItem>>(`/admin/orders${toQuery(params)}`),

  getOrder: (id: string) => apiClient.get<AdminOrderDetail>(`/admin/orders/${id}`),

  updateOrderStatus: (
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
  ) => apiClient.patch<AdminOrderDetail>(`/admin/orders/${id}/status`, input),

  updateOrderNotes: (id: string, admin_note: string | null) =>
    apiClient.patch<AdminOrderDetail>(`/admin/orders/${id}/notes`, { admin_note }),

  refundOrder: (
    id: string,
    input: { amount_cents?: number; restock?: boolean; reason?: string },
  ) => apiClient.post<RefundResult>(`/admin/orders/${id}/refund`, input),

  // Customers ----------------------------------------------------------
  listCustomers: (params: {
    q?: string;
    is_active?: boolean;
    page?: number;
    limit?: number;
  }) =>
    apiClient.get<Paginated<AdminCustomerListItem>>(
      `/admin/customers${toQuery(params)}`,
    ),

  getCustomer: (id: string, page = 1) =>
    apiClient.get<AdminCustomerDetail>(`/admin/customers/${id}?page=${page}&limit=10`),

  setCustomerStatus: (id: string, is_active: boolean) =>
    apiClient.patch<AdminCustomerListItem>(`/admin/customers/${id}/status`, {
      is_active,
    }),

  // Coupons --------------------------------------------------------------
  listCoupons: (params: { q?: string; is_active?: boolean; page?: number; limit?: number }) =>
    apiClient.get<Paginated<Coupon>>(`/admin/coupons${toQuery(params)}`),

  createCoupon: (input: CouponInput) => apiClient.post<Coupon>("/admin/coupons", input),

  updateCoupon: (id: string, input: Partial<CouponInput>) =>
    apiClient.patch<Coupon>(`/admin/coupons/${id}`, input),

  deleteCoupon: (id: string) =>
    apiClient.delete<{ deleted: boolean }>(`/admin/coupons/${id}`),

  // Inventory ------------------------------------------------------------
  listInventory: (params: { q?: string; low_stock_only?: boolean }) =>
    apiClient.get<LowStockRow[]>(`/admin/inventory${toQuery(params)}`),

  listMovements: (params: { product_id?: string; page?: number; limit?: number }) =>
    apiClient.get<Paginated<InventoryMovement>>(
      `/admin/inventory/movements${toQuery(params)}`,
    ),
};
