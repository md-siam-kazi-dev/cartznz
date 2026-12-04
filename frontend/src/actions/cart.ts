"use server";

/** Cart Server Actions (server cart is authoritative for logged-in users). */
import { backend, runAction } from "@/server/backend";
import type { ServerCart } from "@/types/shop";

export async function getCartAction() {
  return runAction(() => backend.get<ServerCart>("/cart"));
}

export async function addCartItemAction(
  productId: string,
  variantId: string | null,
  quantity: number,
) {
  return runAction(() =>
    backend.post<ServerCart>("/cart/items", {
      product_id: productId,
      variant_id: variantId,
      quantity,
    }),
  );
}

export async function updateCartItemAction(itemId: string, quantity: number) {
  return runAction(() =>
    backend.patch<ServerCart>(`/cart/items/${itemId}`, { quantity }),
  );
}

export async function removeCartItemAction(itemId: string) {
  return runAction(() => backend.delete<ServerCart>(`/cart/items/${itemId}`));
}

export async function clearCartAction() {
  return runAction(() => backend.delete<ServerCart>("/cart"));
}

/** Guest-cart merge on login: local guest items are merged into the
 *  server cart exactly once per session (backend caps at stock). */
export async function mergeCartAction(
  items: { product_id: string; variant_id: string | null; quantity: number }[],
) {
  return runAction(() => backend.post<ServerCart>("/cart/merge", { items }));
}

export async function applyCouponAction(code: string) {
  return runAction(() => backend.post<ServerCart>("/cart/coupon", { code }));
}

export async function removeCouponAction() {
  return runAction(() => backend.delete<ServerCart>("/cart/coupon"));
}
