import { apiClient } from "@/services/api-client";
import type { Paginated } from "@/types/api";
import type {
  AddressInput,
  AddressSelection,
  CreateOrderResult,
  Order,
  OrderPreview,
  OrderTracking,
} from "@/types/shop";

/** Order + checkout endpoints — Phase 4. Order creation requires an
 *  Idempotency-Key header so a retry returns the original order. */
export interface CreateOrderInput {
  address_id?: string;
  shipping_address?: AddressInput;
  customer_note?: string | null;
}

export const orderService = {
  preview: (selection: AddressSelection, couponCode?: string) =>
    apiClient.post<OrderPreview>("/orders/preview", {
      ...selection,
      coupon_code: couponCode,
    }),
  create: (
    selection: AddressSelection,
    idempotencyKey: string,
    customerNote?: string,
  ) =>
    apiClient.postWithHeaders<CreateOrderResult>(
      "/orders",
      { ...selection, customer_note: customerNote },
      { "Idempotency-Key": idempotencyKey },
    ),
  list: (page = 1, limit = 20) =>
    apiClient.get<Paginated<Order>>(`/orders?page=${page}&limit=${limit}`),
  get: (id: string) => apiClient.get<Order>(`/orders/${id}`),
  tracking: (id: string) => apiClient.get<OrderTracking>(`/orders/${id}/tracking`),
  cancel: (id: string) => apiClient.post<Order>(`/orders/${id}/cancel`),
};
