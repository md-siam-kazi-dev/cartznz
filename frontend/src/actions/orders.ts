"use server";

/**
 * Order + checkout Server Actions. Order creation carries the
 * Idempotency-Key header through to the backend so a retry returns the
 * original order. The CreateOrderResult includes the Stripe
 * PaymentIntent client secret — obtained here, server-side; the browser
 * only ever receives the secret value, never the backend URL.
 */
import { backend, runAction } from "@/server/backend";
import type { Paginated } from "@/types/api";
import type {
  AddressSelection,
  CreateOrderResult,
  Order,
  OrderPreview,
  OrderTracking,
} from "@/types/shop";

export async function previewOrderAction(
  selection: AddressSelection,
  couponCode?: string,
) {
  return runAction(() =>
    backend.post<OrderPreview>("/orders/preview", {
      ...selection,
      coupon_code: couponCode,
    }),
  );
}

export async function createOrderAction(
  selection: AddressSelection,
  idempotencyKey: string,
  customerNote?: string,
) {
  return runAction(() =>
    backend.post<CreateOrderResult>(
      "/orders",
      { ...selection, customer_note: customerNote },
      { "Idempotency-Key": idempotencyKey },
    ),
  );
}

export async function listOrdersAction(page = 1, limit = 20) {
  return runAction(() =>
    backend.get<Paginated<Order>>(`/orders?page=${page}&limit=${limit}`),
  );
}

export async function getOrderAction(id: string) {
  return runAction(() => backend.get<Order>(`/orders/${id}`));
}

export async function getOrderTrackingAction(id: string) {
  return runAction(() => backend.get<OrderTracking>(`/orders/${id}/tracking`));
}

export async function cancelOrderAction(id: string) {
  return runAction(() => backend.post<Order>(`/orders/${id}/cancel`));
}
