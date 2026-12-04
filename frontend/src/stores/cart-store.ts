import { create } from "zustand";
import { persist } from "zustand/middleware";

/**
 * Client-side cart UI state only. The backend is authoritative for
 * prices, discounts, shipping and stock (ARCHITECTURE.md section 3.6);
 * unitPriceCents here is display data captured when the item was added.
 */
export interface CartItem {
  productId: string;
  variantId: string | null;
  name: string;
  image: string | null;
  unitPriceCents: number;
  quantity: number;
}

interface CartState {
  items: CartItem[];
  addItem: (item: Omit<CartItem, "quantity">, quantity?: number) => void;
  removeItem: (productId: string, variantId?: string | null) => void;
  setQuantity: (
    productId: string,
    variantId: string | null,
    quantity: number,
  ) => void;
  clearCart: () => void;
}

const keyOf = (productId: string, variantId: string | null) =>
  `${productId}:${variantId ?? ""}`;

export const useCartStore = create<CartState>()(
  persist(
    (set) => ({
      items: [],
      addItem: (item, quantity = 1) =>
        set((state) => {
          const existing = state.items.find(
            (i) => keyOf(i.productId, i.variantId) === keyOf(item.productId, item.variantId),
          );
          if (existing) {
            return {
              items: state.items.map((i) =>
                i === existing ? { ...i, quantity: i.quantity + quantity } : i,
              ),
            };
          }
          return { items: [...state.items, { ...item, quantity }] };
        }),
      removeItem: (productId, variantId = null) =>
        set((state) => ({
          items: state.items.filter(
            (i) => keyOf(i.productId, i.variantId) !== keyOf(productId, variantId),
          ),
        })),
      setQuantity: (productId, variantId, quantity) =>
        set((state) => ({
          items:
            quantity <= 0
              ? state.items.filter(
                  (i) => keyOf(i.productId, i.variantId) !== keyOf(productId, variantId),
                )
              : state.items.map((i) =>
                  keyOf(i.productId, i.variantId) === keyOf(productId, variantId)
                    ? { ...i, quantity }
                    : i,
                ),
        })),
      clearCart: () => set({ items: [] }),
    }),
    { name: "cartznz-cart" },
  ),
);

export function useCartCount(): number {
  return useCartStore((state) =>
    state.items.reduce((sum, item) => sum + item.quantity, 0),
  );
}
