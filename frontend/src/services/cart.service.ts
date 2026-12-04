import { apiClient } from "@/services/api-client";
import type { ServerCart } from "@/types/shop";

/** Server cart endpoints — Phase 4. The server cart is authoritative
 *  for logged-in users: prices and stock are recomputed by the backend
 *  on every read. */
export const cartService = {
  get: () => apiClient.get<ServerCart>("/cart"),
  addItem: (productId: string, variantId: string | null, quantity: number) =>
    apiClient.post<ServerCart>("/cart/items", {
      product_id: productId,
      variant_id: variantId,
      quantity,
    }),
  updateItem: (itemId: string, quantity: number) =>
    apiClient.patch<ServerCart>(`/cart/items/${itemId}`, { quantity }),
  removeItem: (itemId: string) => apiClient.delete<ServerCart>(`/cart/items/${itemId}`),
  clear: () => apiClient.delete<ServerCart>("/cart"),
  merge: (items: { product_id: string; variant_id: string | null; quantity: number }[]) =>
    apiClient.post<ServerCart>("/cart/merge", { items }),
  applyCoupon: (code: string) => apiClient.post<ServerCart>("/cart/coupon", { code }),
  removeCoupon: () => apiClient.delete<ServerCart>("/cart/coupon"),
};
