"use client";

import { useEffect, useRef } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { useCurrentUser } from "@/hooks/use-current-user";
import { ApiError } from "@/services/api-client";
import { cartService } from "@/services/cart.service";
import { useCartStore, type CartItem } from "@/stores/cart-store";
import type { ServerCart } from "@/types/shop";

/**
 * Unified cart access for guests and logged-in users.
 *
 * Guests: the persisted Zustand store is the cart.
 * Logged in: the SERVER cart is authoritative (prices/stock recomputed
 * by the backend). On first sight of a session, any guest items are
 * merged into the server cart exactly once per session (the backend
 * caps quantities at available stock), then the local store is cleared
 * so there is a single source of truth.
 */
export interface CartViewItem {
  key: string;
  /** Server cart item id; null for guest items. */
  itemId: string | null;
  productId: string;
  variantId: string | null;
  slug: string | null;
  name: string;
  image: string | null;
  variantName: string | null;
  unitPriceCents: number;
  quantity: number;
  lineTotalCents: number;
  availableStock: number | null;
  isAvailable: boolean;
}

export interface AddToCartInput {
  productId: string;
  variantId: string | null;
  name: string;
  image: string | null;
  unitPriceCents: number;
}

export function useCart() {
  const { data: user } = useCurrentUser();
  const queryClient = useQueryClient();
  const guestItems = useCartStore((s) => s.items);
  const guestAdd = useCartStore((s) => s.addItem);
  const guestRemove = useCartStore((s) => s.removeItem);
  const guestSetQuantity = useCartStore((s) => s.setQuantity);
  const guestClear = useCartStore((s) => s.clearCart);

  const isServer = !!user;

  const serverQuery = useQuery({
    queryKey: ["cart"],
    queryFn: () => cartService.get(),
    enabled: isServer,
    retry: false,
  });
  const serverCart: ServerCart | undefined = serverQuery.data;

  // Merge the guest cart into the server cart once per user session.
  const mergedForRef = useRef<string | null>(null);
  useEffect(() => {
    if (!user || mergedForRef.current === user.id) return;
    mergedForRef.current = user.id;
    const local = useCartStore.getState().items;
    if (local.length === 0) return;
    cartService
      .merge(
        local.map((i) => ({
          product_id: i.productId,
          variant_id: i.variantId,
          quantity: i.quantity,
        })),
      )
      .then((merged) => {
        queryClient.setQueryData(["cart"], merged);
        useCartStore.getState().clearCart();
        toast.success("Your guest cart was added to your account cart");
      })
      .catch(() => {
        // Keep the guest items; a later page load can retry the merge.
        mergedForRef.current = null;
      });
  }, [user, queryClient]);

  const items: CartViewItem[] = isServer
    ? (serverCart?.items ?? []).map((i) => ({
        key: i.item_id,
        itemId: i.item_id,
        productId: i.product_id,
        variantId: i.variant_id,
        slug: i.slug,
        name: i.name,
        image: i.image,
        variantName: i.variant_name,
        unitPriceCents: i.unit_price,
        quantity: i.quantity,
        lineTotalCents: i.line_total,
        availableStock: i.available_stock,
        isAvailable: i.is_available,
      }))
    : guestItems.map((i) => ({
        key: `${i.productId}:${i.variantId ?? ""}`,
        itemId: null,
        productId: i.productId,
        variantId: i.variantId,
        slug: null,
        name: i.name,
        image: i.image,
        variantName: null,
        unitPriceCents: i.unitPriceCents,
        quantity: i.quantity,
        lineTotalCents: i.unitPriceCents * i.quantity,
        availableStock: null,
        isAvailable: true,
      }));

  const count = isServer
    ? (serverCart?.item_count ?? 0)
    : guestItems.reduce((sum, i) => sum + i.quantity, 0);

  const subtotalCents = isServer
    ? (serverCart?.subtotal ?? 0)
    : guestItems.reduce((sum, i) => sum + i.unitPriceCents * i.quantity, 0);

  function applyServerCart(cart: ServerCart) {
    queryClient.setQueryData(["cart"], cart);
  }

  function reportError(err: unknown) {
    toast.error(
      err instanceof ApiError ? err.message : "Something went wrong updating your cart",
    );
  }

  async function add(input: AddToCartInput, quantity = 1) {
    if (isServer) {
      try {
        applyServerCart(
          await cartService.addItem(input.productId, input.variantId, quantity),
        );
        toast.success(`${input.name} added to cart`);
      } catch (err) {
        reportError(err);
      }
      return;
    }
    guestAdd(
      {
        productId: input.productId,
        variantId: input.variantId,
        name: input.name,
        image: input.image,
        unitPriceCents: input.unitPriceCents,
      },
      quantity,
    );
    toast.success(`${input.name} added to cart`);
  }

  async function setQuantity(item: CartViewItem, quantity: number) {
    if (isServer) {
      if (!item.itemId) return;
      try {
        applyServerCart(await cartService.updateItem(item.itemId, quantity));
      } catch (err) {
        reportError(err);
      }
      return;
    }
    guestSetQuantity(item.productId, item.variantId, quantity);
  }

  async function remove(item: CartViewItem) {
    if (isServer) {
      if (!item.itemId) return;
      try {
        applyServerCart(await cartService.removeItem(item.itemId));
      } catch (err) {
        reportError(err);
      }
      return;
    }
    guestRemove(item.productId, item.variantId);
  }

  async function clear() {
    if (isServer) {
      try {
        applyServerCart(await cartService.clear());
      } catch (err) {
        reportError(err);
      }
      return;
    }
    guestClear();
  }

  return {
    isServer,
    isLoading: isServer && serverQuery.isLoading,
    items,
    count,
    subtotalCents,
    serverCart,
    refreshCart: () => queryClient.invalidateQueries({ queryKey: ["cart"] }),
    add,
    setQuantity,
    remove,
    clear,
  };
}

export type { CartItem };
