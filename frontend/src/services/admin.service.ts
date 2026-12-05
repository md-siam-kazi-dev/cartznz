import {
  adminCreateCouponAction,
  adminDeleteCouponAction,
  adminGetCustomerAction,
  getSettingsAction,
  updateSettingsAction,
  adminGetOrderAction,
  adminListCouponsAction,
  adminListCustomersAction,
  adminListInventoryAction,
  adminListMovementsAction,
  adminListOrdersAction,
  adminOverviewAction,
  adminRefundOrderAction,
  adminSetCustomerStatusAction,
  adminUpdateCouponAction,
  adminUpdateOrderNotesAction,
  adminUpdateOrderStatusAction,
} from "@/actions/admin";
import { unwrap } from "@/lib/api-error";
import type { CouponInput, StoreSettings } from "@/types/admin";

/**
 * Admin service — facade over the admin Server Actions
 * (src/actions/admin.ts). Admin dashboard + operations endpoints
 * (Phase 5).
 */
export const adminService = {
  overview: async (days: number) => unwrap(await adminOverviewAction(days)),

  // Orders -------------------------------------------------------------
  listOrders: async (params: {
    q?: string;
    order_status?: string;
    payment_status?: string;
    from?: string;
    to?: string;
    page?: number;
    limit?: number;
  }) => unwrap(await adminListOrdersAction(params)),

  getOrder: async (id: string) => unwrap(await adminGetOrderAction(id)),

  updateOrderStatus: async (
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
  ) => unwrap(await adminUpdateOrderStatusAction(id, input)),

  updateOrderNotes: async (id: string, admin_note: string | null) =>
    unwrap(await adminUpdateOrderNotesAction(id, admin_note)),

  refundOrder: async (
    id: string,
    input: { amount_cents?: number; restock?: boolean; reason?: string },
  ) => unwrap(await adminRefundOrderAction(id, input)),

  // Customers ----------------------------------------------------------
  listCustomers: async (params: {
    q?: string;
    is_active?: boolean;
    page?: number;
    limit?: number;
  }) => unwrap(await adminListCustomersAction(params)),

  getCustomer: async (id: string, page = 1) =>
    unwrap(await adminGetCustomerAction(id, page)),

  setCustomerStatus: async (id: string, is_active: boolean) =>
    unwrap(await adminSetCustomerStatusAction(id, is_active)),

  // Coupons --------------------------------------------------------------
  listCoupons: async (params: {
    q?: string;
    is_active?: boolean;
    page?: number;
    limit?: number;
  }) => unwrap(await adminListCouponsAction(params)),

  createCoupon: async (input: CouponInput) =>
    unwrap(await adminCreateCouponAction(input)),

  updateCoupon: async (id: string, input: Partial<CouponInput>) =>
    unwrap(await adminUpdateCouponAction(id, input)),

  deleteCoupon: async (id: string) => unwrap(await adminDeleteCouponAction(id)),

  // Settings ---------------------------------------------------------------
  getSettings: async () => unwrap(await getSettingsAction()),

  updateSettings: async (input: StoreSettings) =>
    unwrap(await updateSettingsAction(input)),

  // Inventory ------------------------------------------------------------
  listInventory: async (params: { q?: string; low_stock_only?: boolean }) =>
    unwrap(await adminListInventoryAction(params)),

  listMovements: async (params: {
    product_id?: string;
    page?: number;
    limit?: number;
  }) => unwrap(await adminListMovementsAction(params)),
};
