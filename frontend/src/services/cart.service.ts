import {
  addCartItemAction,
  applyCouponAction,
  clearCartAction,
  getCartAction,
  mergeCartAction,
  removeCartItemAction,
  removeCouponAction,
  updateCartItemAction,
} from "@/actions/cart";
import { unwrap } from "@/lib/api-error";

/**
 * Cart service — facade over the cart Server Actions (src/actions/cart.ts).
 * The server cart is authoritative for logged-in users: prices and stock
 * are recomputed by the backend on every read.
 */
export const cartService = {
  get: async () => unwrap(await getCartAction()),
  addItem: async (
    productId: string,
    variantId: string | null,
    quantity: number,
  ) => unwrap(await addCartItemAction(productId, variantId, quantity)),
  updateItem: async (itemId: string, quantity: number) =>
    unwrap(await updateCartItemAction(itemId, quantity)),
  removeItem: async (itemId: string) =>
    unwrap(await removeCartItemAction(itemId)),
  clear: async () => unwrap(await clearCartAction()),
  merge: async (
    items: { product_id: string; variant_id: string | null; quantity: number }[],
  ) => unwrap(await mergeCartAction(items)),
  applyCoupon: async (code: string) => unwrap(await applyCouponAction(code)),
  removeCoupon: async () => unwrap(await removeCouponAction()),
};
