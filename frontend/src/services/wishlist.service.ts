import { apiClient } from "@/services/api-client";
import type { ServerCart, WishlistData } from "@/types/shop";

/** Wishlist endpoints — Phase 4 (logged-in users only). */
export const wishlistService = {
  get: () => apiClient.get<WishlistData>("/wishlist"),
  add: (productId: string) =>
    apiClient.post<WishlistData>("/wishlist", { product_id: productId }),
  remove: (productId: string) =>
    apiClient.delete<WishlistData>(`/wishlist/${productId}`),
  moveToCart: (productId: string) =>
    apiClient.post<ServerCart>(`/wishlist/${productId}/move-to-cart`),
};
