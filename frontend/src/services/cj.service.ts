import {
  cjCancelFulfillmentAction,
  cjConfirmPayAction,
  cjCreateOrderAction,
  cjFreightQuotesAction,
  cjImportAction,
  cjSearchAction,
  cjSyncAllAction,
  cjSyncFulfillmentAction,
  deleteCjSettingsAction,
  getCjCategoriesAction,
  getCjFulfillmentAction,
  getCjProductStockAction,
  getCjSettingsAction,
  getCjWarehousesAction,
  updateCjSettingsAction,
} from "@/actions/cj";
import { unwrap } from "@/lib/api-error";

/**
 * CJ Dropshipping service — facade over the CJ Server Actions
 * (src/actions/cj.ts). Admin only; the backend enforces the role.
 */
export const cjService = {
  getSettings: async () => unwrap(await getCjSettingsAction()),
  updateSettings: async (apiKey: string) =>
    unwrap(await updateCjSettingsAction(apiKey)),
  deleteSettings: async () => unwrap(await deleteCjSettingsAction()),
  search: async (params: {
    q?: string;
    page?: number;
    size?: number;
    category_id?: string;
  }) => unwrap(await cjSearchAction(params)),
  categories: async () => unwrap(await getCjCategoriesAction()),
  warehouses: async () => unwrap(await getCjWarehousesAction()),
  productStock: async (productId: string) =>
    unwrap(await getCjProductStockAction(productId)),
  import: async (input: { cj_product_id: string; category_id: string }) =>
    unwrap(await cjImportAction(input)),
  syncAll: async () => unwrap(await cjSyncAllAction()),
  // Order fulfillment (Batch B)
  getFulfillment: async (orderId: string) =>
    unwrap(await getCjFulfillmentAction(orderId)),
  freightQuotes: async (orderId: string, startCountryCode?: string) =>
    unwrap(await cjFreightQuotesAction(orderId, startCountryCode)),
  createOrder: async (
    orderId: string,
    input: { logistics_name: string; sandbox: boolean; freight_cents?: number },
  ) => unwrap(await cjCreateOrderAction(orderId, input)),
  confirmPay: async (orderId: string) =>
    unwrap(await cjConfirmPayAction(orderId)),
  syncFulfillment: async (orderId: string) =>
    unwrap(await cjSyncFulfillmentAction(orderId)),
  cancelFulfillment: async (orderId: string) =>
    unwrap(await cjCancelFulfillmentAction(orderId)),
};
