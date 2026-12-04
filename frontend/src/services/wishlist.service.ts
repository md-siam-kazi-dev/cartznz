import {
  addWishlistAction,
  getWishlistAction,
  moveWishlistToCartAction,
  removeWishlistAction,
} from "@/actions/wishlist";
import { unwrap } from "@/lib/api-error";

/**
 * Wishlist service — facade over the wishlist Server Actions
 * (src/actions/wishlist.ts). Logged-in users only.
 */
export const wishlistService = {
  get: async () => unwrap(await getWishlistAction()),
  add: async (productId: string) => unwrap(await addWishlistAction(productId)),
  remove: async (productId: string) =>
    unwrap(await removeWishlistAction(productId)),
  moveToCart: async (productId: string) =>
    unwrap(await moveWishlistToCartAction(productId)),
};
