"use client";
import Image from "next/image";

import { useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { Minus, Plus, ShoppingCart, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { Container } from "@/components/shared/container";
import { EmptyState } from "@/components/shared/empty-state";
import { PriceDisplay } from "@/components/shared/price-display";
import { CartSkeleton } from "@/components/skeletons/commerce-skeletons";
import { Button } from "@/components/ui/button";
import { useCart } from "@/hooks/use-cart";
import { useCurrentUser } from "@/hooks/use-current-user";
import { formatUsd } from "@/lib/utils";
import { ApiError } from "@/lib/api-error";
import { cartService } from "@/services/cart.service";

/** Flat-rate shipping preview mirrors the backend pricing defaults;
 *  the authoritative shipping is computed by /orders/preview at
 *  checkout. */
const FLAT_SHIPPING_CENTS = 999;
const FREE_SHIPPING_THRESHOLD_CENTS = 7500;

export default function CartPage() {
  const router = useRouter();
  const { data: user } = useCurrentUser();
  const cart = useCart();
  const [couponCode, setCouponCode] = useState("");
  const [couponBusy, setCouponBusy] = useState(false);

  const discount = cart.isServer ? (cart.serverCart?.coupon_discount ?? 0) : 0;
  const postDiscount = Math.max(0, cart.subtotalCents - discount);
  const shipping =
    cart.items.length === 0 || postDiscount >= FREE_SHIPPING_THRESHOLD_CENTS
      ? 0
      : FLAT_SHIPPING_CENTS;
  const total = postDiscount + shipping;

  async function applyCoupon() {
    if (!couponCode.trim()) return;
    setCouponBusy(true);
    try {
      const next = await cartService.applyCoupon(couponCode.trim());
      cart.refreshCart();
      toast.success(`Coupon ${next.coupon_code} applied`);
      setCouponCode("");
    } catch (err) {
      toast.error(err instanceof ApiError ? err.message : "Could not apply that coupon");
    } finally {
      setCouponBusy(false);
    }
  }

  async function removeCoupon() {
    setCouponBusy(true);
    try {
      await cartService.removeCoupon();
      cart.refreshCart();
      toast.success("Coupon removed");
    } catch (err) {
      toast.error(err instanceof ApiError ? err.message : "Could not remove the coupon");
    } finally {
      setCouponBusy(false);
    }
  }

  function onCheckout() {
    if (!user) {
      router.push("/login?next=/checkout");
      return;
    }
    router.push("/checkout");
  }

  return (
    <Container as="main" className="py-10">
      <h1 className="mb-6 text-3xl font-semibold tracking-tight">Shopping cart</h1>

      {/* Reserve the skeleton's height so the empty/items swap
          never shifts the footer (CLS). */}
      <div className="flex min-h-[42rem] flex-col lg:min-h-[21rem] [&>*]:flex-1">
      {cart.isLoading ? (
        <CartSkeleton />
      ) : cart.items.length === 0 ? (
        <EmptyState
          headingLevel={2}
          title="Your cart is empty"
          description="Browse the catalog and add something you like."
          action={
            <Button asChild>
              <Link href="/products">Continue shopping</Link>
            </Button>
          }
        />
      ) : (
        <div className="grid gap-8 lg:grid-cols-[1fr_360px]">
          <div className="flex flex-col divide-y divide-border rounded-xl border border-border">
            {cart.items.map((item) => (
              <div key={item.key} className="flex gap-4 p-4">
                {item.image ? (
                  <Image
                    src={item.image}
                    alt={item.name}
                    width={80}
                    height={80}
                    className="h-20 w-20 shrink-0 rounded-lg object-cover"
                  />
                ) : (
                  <div className="flex h-20 w-20 shrink-0 items-center justify-center rounded-lg bg-muted text-xs text-muted-foreground">
                    No image
                  </div>
                )}
                <div className="flex flex-1 flex-col gap-1">
                  <div className="flex items-start justify-between gap-3">
                    {item.slug ? (
                      <Link
                        href={`/products/${item.slug}`}
                        className="font-medium leading-snug hover:underline"
                      >
                        {item.name}
                      </Link>
                    ) : (
                      <span className="font-medium leading-snug">{item.name}</span>
                    )}
                    <button
                      type="button"
                      onClick={() => void cart.remove(item)}
                      aria-label={`Remove ${item.name}`}
                      className="text-muted-foreground transition hover:text-destructive"
                    >
                      <Trash2 className="h-4 w-4" />
                    </button>
                  </div>
                  {item.variantName && (
                    <span className="text-sm text-muted-foreground">
                      {item.variantName}
                    </span>
                  )}
                  {!item.isAvailable && (
                    <span className="text-sm font-medium text-destructive">
                      This item is no longer available — remove it to check out.
                    </span>
                  )}
                  {item.availableStock != null && (
                    <span className="text-xs text-muted-foreground">
                      {item.availableStock} available
                    </span>
                  )}
                  <div className="mt-auto flex items-center justify-between pt-2">
                    <div className="flex items-center gap-1">
                      <Button
                        variant="outline"
                        size="icon"
                        className="h-8 w-8"
                        disabled={item.quantity <= 1}
                        onClick={() => void cart.setQuantity(item, item.quantity - 1)}
                        aria-label="Decrease quantity"
                      >
                        <Minus className="h-4 w-4" />
                      </Button>
                      <span className="w-10 text-center text-sm font-medium tabular-nums">
                        {item.quantity}
                      </span>
                      <Button
                        variant="outline"
                        size="icon"
                        className="h-8 w-8"
                        disabled={
                          item.availableStock != null &&
                          item.quantity >= item.availableStock
                        }
                        onClick={() => void cart.setQuantity(item, item.quantity + 1)}
                        aria-label="Increase quantity"
                      >
                        <Plus className="h-4 w-4" />
                      </Button>
                    </div>
                    <PriceDisplay cents={item.lineTotalCents} />
                  </div>
                </div>
              </div>
            ))}
            <div className="flex justify-end p-4">
              <Button variant="ghost" size="sm" onClick={() => void cart.clear()}>
                Clear cart
              </Button>
            </div>
          </div>

          <aside className="flex h-fit flex-col gap-4 rounded-xl border border-border p-5">
            <h2 className="text-lg font-semibold">Order summary</h2>

            {cart.isServer ? (
              cart.serverCart?.coupon_code ? (
                <div className="flex items-center justify-between rounded-lg bg-muted px-3 py-2 text-sm">
                  <span>
                    Coupon <strong>{cart.serverCart.coupon_code}</strong>
                    {discount > 0 && <> — saves {formatUsd(discount)}</>}
                  </span>
                  <button
                    type="button"
                    onClick={() => void removeCoupon()}
                    disabled={couponBusy}
                    className="font-medium text-destructive hover:underline"
                  >
                    Remove
                  </button>
                </div>
              ) : (
                <div className="flex gap-2">
                  <input
                    value={couponCode}
                    onChange={(e) => setCouponCode(e.target.value)}
                    placeholder="Coupon code"
                    className="h-10 flex-1 rounded-md border border-input bg-background px-3 text-sm uppercase"
                  />
                  <Button
                    variant="outline"
                    onClick={() => void applyCoupon()}
                    disabled={couponBusy || !couponCode.trim()}
                  >
                    Apply
                  </Button>
                </div>
              )
            ) : (
              <p className="text-sm text-muted-foreground">
                Sign in to apply a coupon — coupons are validated by the server
                against your account cart.
              </p>
            )}

            <dl className="flex flex-col gap-2 text-sm">
              <div className="flex justify-between">
                <dt className="text-muted-foreground">Subtotal</dt>
                <dd className="tabular-nums">{formatUsd(cart.subtotalCents)}</dd>
              </div>
              {discount > 0 && (
                <div className="flex justify-between">
                  <dt className="text-muted-foreground">Discount</dt>
                  <dd className="tabular-nums">-{formatUsd(discount)}</dd>
                </div>
              )}
              <div className="flex justify-between">
                <dt className="text-muted-foreground">Shipping (estimate)</dt>
                <dd className="tabular-nums">
                  {shipping === 0 ? (
                    <span className="font-medium text-success">Free shipping</span>
                  ) : (
                    formatUsd(shipping)
                  )}
                </dd>
              </div>
              <div className="flex justify-between border-t border-border pt-2 text-base font-semibold">
                <dt>Total (estimate)</dt>
                <dd className="tabular-nums">{formatUsd(total)}</dd>
              </div>
            </dl>
            <p className="text-xs text-muted-foreground">
              Final pricing and stock are validated by the server at checkout.
            </p>
            <Button size="lg" onClick={onCheckout}>
              <ShoppingCart /> Checkout
            </Button>
            {!user && (
              <p className="text-center text-xs text-muted-foreground">
                You will be asked to sign in before checking out.
              </p>
            )}
          </aside>
        </div>
      )}
      </div>
    </Container>
  );
}
