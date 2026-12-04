"use server";

/** Wishlist Server Actions (logged-in users only). */
import { backend, runAction } from "@/server/backend";
import type { ServerCart, WishlistData } from "@/types/shop";

export async function getWishlistAction() {
  return runAction(() => backend.get<WishlistData>("/wishlist"));
}

export async function addWishlistAction(productId: string) {
  return runAction(() =>
    backend.post<WishlistData>("/wishlist", { product_id: productId }),
  );
}

export async function removeWishlistAction(productId: string) {
  return runAction(() =>
    backend.delete<WishlistData>(`/wishlist/${productId}`),
  );
}

export async function moveWishlistToCartAction(productId: string) {
  return runAction(() =>
    backend.post<ServerCart>(`/wishlist/${productId}/move-to-cart`),
  );
}
