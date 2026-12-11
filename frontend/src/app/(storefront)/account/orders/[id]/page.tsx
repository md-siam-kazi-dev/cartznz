"use client";

import { Suspense, use } from "react";
import Image from "next/image";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { OrderDetailSkeleton } from "@/components/skeletons/commerce-skeletons";
import { Button } from "@/components/ui/button";
import { formatUsd } from "@/lib/utils";
import { ApiError } from "@/lib/api-error";
import { orderService } from "@/services/order.service";

export default function AccountOrderDetailPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  return (
    <Suspense fallback={<OrderDetailSkeleton />}>
      <OrderDetailInner params={params} />
    </Suspense>
  );
}

function OrderDetailInner({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);
  const queryClient = useQueryClient();
  const query = useQuery({
    queryKey: ["orders", id],
    queryFn: () => orderService.get(id),
    retry: false,
  });
  const order = query.data;

  const canCancel =
    !!order &&
    order.order_status === "pending" &&
    (order.payment_status === "pending" || order.payment_status === "failed");

  async function handleCancel() {
    if (!window.confirm("Cancel this order? Reserved stock will be released.")) return;
    try {
      await orderService.cancel(id);
      toast.success("Order cancelled");
      queryClient.invalidateQueries({ queryKey: ["orders"] });
    } catch (err) {
      toast.error(err instanceof ApiError ? err.message : "Could not cancel this order");
    }
  }

  if (query.isLoading) {
    return <OrderDetailSkeleton />;
  }
  if (!order) {
    return (
      <p className="text-sm text-muted-foreground">
        This order could not be loaded. It may not exist.
      </p>
    );
  }

  const address = order.shipping_address;

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h2 className="text-2xl font-semibold tracking-tight">
            Order {order.order_number}
          </h2>
          <p className="text-sm text-muted-foreground">
            Placed {new Date(order.created_at).toLocaleString()}
          </p>
        </div>
        <div className="flex flex-col items-end gap-1 text-sm">
          <span className="capitalize">
            Status: <strong>{order.order_status}</strong>
          </span>
          <span className="capitalize">
            Payment: <strong>{order.payment_status}</strong>
          </span>
          {canCancel && (
            <Button
              size="sm"
              variant="destructive"
              className="mt-2"
              onClick={() => void handleCancel()}
            >
              Cancel order
            </Button>
          )}
        </div>
      </div>

      <div className="grid gap-6 lg:grid-cols-[1fr_320px]">
        <div className="flex flex-col gap-6">
          <section className="rounded-xl border border-border">
            <h3 className="border-b border-border p-4 font-semibold">Items</h3>
            <div className="flex flex-col divide-y divide-border">
              {order.items.map((item, index) => (
                <div key={index} className="flex gap-4 p-4">
                  {item.image ? (
                    <Image
                      src={item.image}
                      alt={item.name}
                      width={64}
                      height={64}
                      className="h-16 w-16 rounded-lg object-cover"
                    />
                  ) : (
                    <div className="flex h-16 w-16 items-center justify-center rounded-lg bg-muted text-xs text-muted-foreground">
                      No image
                    </div>
                  )}
                  <div className="flex flex-1 flex-col">
                    <span className="font-medium">{item.name}</span>
                    <span className="text-sm text-muted-foreground">
                      {item.variant_name ?? "Standard"} · SKU {item.sku}
                    </span>
                    <span className="text-sm text-muted-foreground">
                      {formatUsd(item.unit_price)} × {item.quantity}
                    </span>
                  </div>
                  <span className="font-semibold tabular-nums">
                    {formatUsd(item.line_total)}
                  </span>
                </div>
              ))}
            </div>
          </section>

          <section className="rounded-xl border border-border p-4">
            <h3 className="mb-3 font-semibold">Tracking timeline</h3>
            <ol className="flex flex-col gap-3">
              {order.status_history.map((entry, index) => (
                <li key={index} className="flex gap-3">
                  <span className="mt-1.5 h-2.5 w-2.5 shrink-0 rounded-full bg-primary" />
                  <div>
                    <p className="text-sm font-medium capitalize">
                      {entry.status.replaceAll("_", " ")}
                    </p>
                    <p className="text-xs text-muted-foreground">
                      {new Date(entry.created_at).toLocaleString()}
                      {entry.note && <> — {entry.note}</>}
                    </p>
                  </div>
                </li>
              ))}
            </ol>
          </section>
        </div>

        <div className="flex flex-col gap-6">
          <section className="h-fit rounded-xl border border-border p-4">
            <h3 className="mb-3 font-semibold">Pricing</h3>
            <dl className="flex flex-col gap-2 text-sm">
              <div className="flex justify-between">
                <dt className="text-muted-foreground">Subtotal</dt>
                <dd className="tabular-nums">{formatUsd(order.pricing.subtotal)}</dd>
              </div>
              {order.pricing.discount > 0 && (
                <div className="flex justify-between">
                  <dt className="text-muted-foreground">
                    Discount{order.coupon ? ` (${order.coupon.code})` : ""}
                  </dt>
                  <dd className="tabular-nums">-{formatUsd(order.pricing.discount)}</dd>
                </div>
              )}
              <div className="flex justify-between">
                <dt className="text-muted-foreground">Shipping</dt>
                <dd className="tabular-nums">
                  {order.pricing.shippingCost === 0
                    ? "Free"
                    : formatUsd(order.pricing.shippingCost)}
                </dd>
              </div>
              <div className="flex justify-between border-t border-border pt-2 font-semibold">
                <dt>Total</dt>
                <dd className="tabular-nums">{formatUsd(order.pricing.total)}</dd>
              </div>
            </dl>
          </section>

          <section className="h-fit rounded-xl border border-border p-4">
            <h3 className="mb-2 font-semibold">Delivery address</h3>
            <p className="text-sm leading-relaxed text-muted-foreground">
              {address.fullName}
              <br />
              {address.addressLine1}
              {address.addressLine2 && (
                <>
                  <br />
                  {address.addressLine2}
                </>
              )}
              <br />
              {address.city}, {address.state} {address.postalCode}
              <br />
              {address.country}
              <br />
              {address.phone}
            </p>
            {order.customer_note && (
              <>
                <h3 className="mb-1 mt-4 font-semibold">Your note</h3>
                <p className="text-sm text-muted-foreground">{order.customer_note}</p>
              </>
            )}
          </section>
        </div>
      </div>
    </div>
  );
}
