import {
  cjImportAction,
  cjSearchAction,
  cjSyncAllAction,
  deleteCjSettingsAction,
  getCjSettingsAction,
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
  search: async (params: { q?: string; page?: number; size?: number }) =>
    unwrap(await cjSearchAction(params)),
  import: async (input: { cj_product_id: string; category_id: string }) =>
    unwrap(await cjImportAction(input)),
  syncAll: async () => unwrap(await cjSyncAllAction()),
};
