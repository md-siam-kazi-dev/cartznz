"use client";

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { useCurrentUser } from "@/hooks/use-current-user";
import { ApiError } from "@/services/api-client";
import { wishlistService } from "@/services/wishlist.service";

/**
 * Wishlist access for logged-in users. Guests get an honest sign-in
 * prompt instead of a fake local wishlist.
 */
export function useWishlist() {
  const { data: user } = useCurrentUser();
  const queryClient = useQueryClient();

  const query = useQuery({
    queryKey: ["wishlist"],
    queryFn: () => wishlistService.get(),
    enabled: !!user,
    retry: false,
  });

  const productIds = query.data?.product_ids ?? [];

  function isWished(productId: string): boolean {
    return productIds.includes(productId);
  }

  async function toggle(productId: string, productName?: string) {
    if (!user) {
      toast.info("Sign in to save items to your wishlist");
      return;
    }
    try {
      const next = isWished(productId)
        ? await wishlistService.remove(productId)
        : await wishlistService.add(productId);
      queryClient.setQueryData(["wishlist"], next);
      toast.success(
        isWished(productId)
          ? "Removed from wishlist"
          : `${productName ?? "Item"} saved to your wishlist`,
      );
    } catch (err) {
      toast.error(
        err instanceof ApiError ? err.message : "Could not update your wishlist",
      );
    }
  }

  return {
    isLoggedIn: !!user,
    isLoading: query.isLoading,
    productIds,
    items: query.data?.items ?? [],
    isWished,
    toggle,
    refresh: () => queryClient.invalidateQueries({ queryKey: ["wishlist"] }),
  };
}
