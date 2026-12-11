"use client";

import { useRef, useState } from "react";
import Link from "next/link";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { AlertTriangle, Lock } from "lucide-react";
import { toast } from "sonner";

import { Container } from "@/components/shared/container";
import { EmptyState } from "@/components/shared/empty-state";
import { AddressOptionsSkeleton } from "@/components/skeletons/commerce-skeletons";
import { Button } from "@/components/ui/button";
import { AddressForm } from "@/features/account/components/address-form";
import { StripePaymentForm } from "@/features/checkout/components/stripe-payment-form";
import { useCart } from "@/hooks/use-cart";
import { formatUsd } from "@/lib/utils";
import { ApiError } from "@/lib/api-error";
import { addressService } from "@/services/address.service";
import { orderService } from "@/services/order.service";
import type { AddressInput, CreateOrderResult, OrderPreview } from "@/types/shop";

const PUBLISHABLE_KEY = process.env.NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY;

export default function CheckoutPage() {
  const cart = useCart();
  const queryClient = useQueryClient();
  // One idempotency key per checkout attempt sequence: generated lazily
  // in the place-order handler and reused on retries, so a double click
  // or a retry after a network error can never create a duplicate order.
  const idempotencyKeyRef = useRef<string | null>(null);

  const [selectedAddressId, setSelectedAddressId] = useState<string | null>(null);
  const [addingNew, setAddingNew] = useState(false);
  const [savingAddress, setSavingAddress] = useState(false);
  const [customerNote, setCustomerNote] = useState("");
  const [placing, setPlacing] = useState(false);
  const [created, setCreated] = useState<CreateOrderResult | null>(null);
  const [placeError, setPlaceError] = useState<string | null>(null);

  const addressesQuery = useQuery({
    queryKey: ["addresses"],
    queryFn: () => addressService.list(),
    retry: false,
  });
  const addresses = addressesQuery.data ?? [];
  const effectiveAddressId =
    selectedAddressId ??
    addresses.find((a) => a.is_default)?.id ??
    addresses[0]?.id ??
    null;

  const previewQuery = useQuery({
    queryKey: ["orders", "preview", effectiveAddressId],
    queryFn: () =>
      orderService.preview({ address_id: effectiveAddressId as string }),
    enabled: !!effectiveAddressId && !created,
    retry: false,
  });
  const preview: OrderPreview | undefined = previewQuery.data;

  async function handleAddAddress(input: AddressInput) {
    setSavingAddress(true);
    try {
      const saved = await addressService.create(input);
      queryClient.invalidateQueries({ queryKey: ["addresses"] });
      setSelectedAddressId(saved.id);
      setAddingNew(false);
      toast.success("Address saved");
    } catch (err) {
      toast.error(err instanceof ApiError ? err.message : "Could not save that address");
    } finally {
      setSavingAddress(false);
    }
  }

  async function handlePlaceOrder() {
    if (!effectiveAddressId) {
      toast.error("Choose a delivery address first");
      return;
    }
    setPlacing(true);
    setPlaceError(null);
    if (idempotencyKeyRef.current === null) {
      idempotencyKeyRef.current =
        typeof crypto !== "undefined" && "randomUUID" in crypto
          ? crypto.randomUUID()
          : `cz-${Date.now()}-${Math.random().toString(36).slice(2)}`;
    }
    try {
      const result = await orderService.create(
        { address_id: effectiveAddressId },
        idempotencyKeyRef.current,
        customerNote.trim() ? customerNote.trim() : undefined,
      );
      setCreated(result);
      queryClient.invalidateQueries({ queryKey: ["cart"] });
    } catch (err) {
      setPlaceError(
        err instanceof ApiError ? err.message : "Could not place the order",
      );
    } finally {
      setPlacing(false);
    }
  }

  if (!created && cart.items.length === 0 && !cart.isLoading) {
    return (
      <Container as="main" className="py-10">
        <h1 className="mb-6 text-3xl font-semibold tracking-tight">Checkout</h1>
        <EmptyState
          title="Nothing to check out"
          description="Your cart is empty — add a product first."
          action={
            <Button asChild>
              <Link href="/products">Browse products</Link>
            </Button>
          }
        />
      </Container>
    );
  }

  return (
    <Container as="main" className="py-10">
      <h1 className="mb-6 flex items-center gap-2 text-3xl font-semibold tracking-tight">
        <Lock className="h-6 w-6" /> Checkout
      </h1>

      {!PUBLISHABLE_KEY && (
        <div className="mb-6 flex gap-3 rounded-xl border border-warning bg-warning/10 p-4 text-sm">
          <AlertTriangle className="h-5 w-5 shrink-0 text-warning" />
          <p>
            <strong>Payments are not configured.</strong> This store has no
            Stripe publishable key set, so orders cannot be paid yet. You can
            still review your cart and pricing below.
          </p>
        </div>
      )}

      <div className="grid gap-8 lg:grid-cols-[1fr_380px]">
        <div className="flex flex-col gap-6">
          <section className="rounded-xl border border-border p-5">
            <h2 className="mb-4 text-lg font-semibold">Delivery address</h2>
            {addressesQuery.isLoading ? (
              <AddressOptionsSkeleton />
            ) : (
              <div className="flex flex-col gap-3">
                {addresses.map((address) => (
                  <label
                    key={address.id}
                    className="flex cursor-pointer items-start gap-3 rounded-lg border border-border p-3 has-[:checked]:border-primary"
                  >
                    <input
                      type="radio"
                      name="address"
                      className="mt-1"
                      checked={effectiveAddressId === address.id}
                      onChange={() => setSelectedAddressId(address.id)}
                      disabled={!!created}
                    />
                    <span className="text-sm leading-relaxed">
                      <strong>{address.label}</strong>
                      {address.is_default && " · default"}
                      <br />
                      {address.full_name}, {address.address_line1}
                      {address.address_line2 && `, ${address.address_line2}`}
                      <br />
                      {address.city}, {address.state} {address.postal_code},{" "}
                      {address.country} · {address.phone}
                    </span>
                  </label>
                ))}
                {!addingNew ? (
                  <Button
                    variant="outline"
                    className="self-start"
                    onClick={() => setAddingNew(true)}
                    disabled={!!created}
                  >
                    Add a new address
                  </Button>
                ) : (
                  <div className="rounded-lg border border-border p-4">
                    <AddressForm
                      submitLabel="Save address"
                      busy={savingAddress}
                      onSubmit={handleAddAddress}
                      onCancel={() => setAddingNew(false)}
                    />
                  </div>
                )}
              </div>
            )}
            <label className="mt-4 flex flex-col gap-1 text-sm font-medium">
              Order note (optional)
              <textarea
                value={customerNote}
                onChange={(e) => setCustomerNote(e.target.value)}
                disabled={!!created}
                rows={2}
                className="rounded-md border border-input bg-background px-3 py-2 text-sm"
                placeholder="Anything we should know about this delivery?"
              />
            </label>
          </section>

          {created && (
            <section className="rounded-xl border border-border p-5">
              <h2 className="mb-1 text-lg font-semibold">Payment</h2>
              <p className="mb-4 text-sm text-muted-foreground">
                Order {created.order.order_number} was created for{" "}
                {formatUsd(created.order.pricing.total)}. Complete payment to
                confirm it.
              </p>
              {PUBLISHABLE_KEY && created.client_secret ? (
                <StripePaymentForm
                  publishableKey={PUBLISHABLE_KEY}
                  clientSecret={created.client_secret}
                  orderId={created.order.id}
                />
              ) : (
                <p className="text-sm font-medium text-destructive">
                  Online payment is unavailable for this order right now. The
                  order is saved as pending — please contact support.
                </p>
              )}
            </section>
          )}
        </div>

        <aside className="flex h-fit flex-col gap-4 rounded-xl border border-border p-5">
          <h2 className="text-lg font-semibold">Order summary</h2>
          <div className="flex flex-col divide-y divide-border">
            {(created ? created.order.items : (preview?.items ?? [])).map(
              (item, index) => (
                <div key={index} className="flex justify-between gap-3 py-2 text-sm">
                  <span>
                    {item.name}
                    {item.variant_name && (
                      <span className="text-muted-foreground">
                        {" "}
                        · {item.variant_name}
                      </span>
                    )}{" "}
                    × {item.quantity}
                  </span>
                  <span className="tabular-nums">{formatUsd(item.line_total)}</span>
                </div>
              ),
            )}
            {!created && !preview && cart.items.length > 0 && (
              <p className="py-2 text-sm text-muted-foreground">
                {effectiveAddressId
                  ? "Calculating final pricing…"
                  : "Choose an address to see the final, server-validated pricing."}
              </p>
            )}
          </div>
          {previewQuery.error && !created && (
            <p className="text-sm font-medium text-destructive">
              {previewQuery.error instanceof ApiError
                ? previewQuery.error.message
                : "Pricing could not be calculated for this cart."}
            </p>
          )}
          {(preview || created) &&
            (() => {
              const pricing = created ? created.order.pricing : preview!.pricing;
              return (
                <dl className="flex flex-col gap-2 text-sm">
                  <div className="flex justify-between">
                    <dt className="text-muted-foreground">Subtotal</dt>
                    <dd className="tabular-nums">{formatUsd(pricing.subtotal)}</dd>
                  </div>
                  {pricing.discount > 0 && (
                    <div className="flex justify-between">
                      <dt className="text-muted-foreground">
                        Discount
                        {created?.order.coupon
                          ? ` (${created.order.coupon.code})`
                          : preview?.coupon_code
                            ? ` (${preview.coupon_code})`
                            : ""}
                      </dt>
                      <dd className="tabular-nums">-{formatUsd(pricing.discount)}</dd>
                    </div>
                  )}
                  <div className="flex justify-between">
                    <dt className="text-muted-foreground">Shipping</dt>
                    <dd className="tabular-nums">
                      {pricing.shippingCost === 0
                        ? "Free"
                        : formatUsd(pricing.shippingCost)}
                    </dd>
                  </div>
                  <div className="flex justify-between border-t border-border pt-2 text-base font-semibold">
                    <dt>Total</dt>
                    <dd className="tabular-nums">{formatUsd(pricing.total)}</dd>
                  </div>
                </dl>
              );
            })()}
          {placeError && (
            <p className="text-sm font-medium text-destructive">{placeError}</p>
          )}
          {!created && (
            <Button
              size="lg"
              onClick={() => void handlePlaceOrder()}
              disabled={
                placing || !effectiveAddressId || !preview || !PUBLISHABLE_KEY
              }
            >
              {placing ? "Placing order…" : "Place order"}
            </Button>
          )}
          {created && (
            <Button asChild variant="outline">
              <Link href={`/account/orders/${created.order.id}`}>
                View order details
              </Link>
            </Button>
          )}
        </aside>
      </div>
    </Container>
  );
}
