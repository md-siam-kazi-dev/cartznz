import {
  createAddressAction,
  listAddressesAction,
  removeAddressAction,
  updateAddressAction,
} from "@/actions/addresses";
import { unwrap } from "@/lib/api-error";
import type { AddressInput } from "@/types/shop";

/**
 * Address book service — facade over the address Server Actions
 * (src/actions/addresses.ts). Strictly the caller's own addresses; the
 * backend returns 404 for anyone else's.
 */
export const addressService = {
  list: async () => unwrap(await listAddressesAction()),
  create: async (input: AddressInput) => unwrap(await createAddressAction(input)),
  update: async (id: string, input: AddressInput) =>
    unwrap(await updateAddressAction(id, input)),
  remove: async (id: string) => unwrap(await removeAddressAction(id)),
};
