import {
  cancelOrderAction,
  createOrderAction,
  getOrderAction,
  getOrderTrackingAction,
  listOrdersAction,
  previewOrderAction,
} from "@/actions/orders";
import { unwrap } from "@/lib/api-error";
import type {
  AddressInput,
  AddressSelection,
} from "@/types/shop";

/**
 * Order + checkout service — facade over the order Server Actions
 * (src/actions/orders.ts). Order creation requires an Idempotency-Key
 * header so a retry returns the original order; the action forwards it
 * to the backend server-side.
 */
export interface CreateOrderInput {
  address_id?: string;
  shipping_address?: AddressInput;
  customer_note?: string | null;
}

export const orderService = {
  preview: async (selection: AddressSelection, couponCode?: string) =>
    unwrap(await previewOrderAction(selection, couponCode)),
  create: async (
    selection: AddressSelection,
    idempotencyKey: string,
    customerNote?: string,
  ) => unwrap(await createOrderAction(selection, idempotencyKey, customerNote)),
  list: async (page = 1, limit = 20) =>
    unwrap(await listOrdersAction(page, limit)),
  get: async (id: string) => unwrap(await getOrderAction(id)),
  tracking: async (id: string) => unwrap(await getOrderTrackingAction(id)),
  cancel: async (id: string) => unwrap(await cancelOrderAction(id)),
};
