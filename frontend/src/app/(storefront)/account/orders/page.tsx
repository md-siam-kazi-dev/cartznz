"use client";

import Link from "next/link";
import { useQuery } from "@tanstack/react-query";

import { EmptyState } from "@/components/shared/empty-state";
import { OrderRowsSkeleton } from "@/components/skeletons/commerce-skeletons";
import { Button } from "@/components/ui/button";
import { formatUsd } from "@/lib/utils";
import { orderService } from "@/services/order.service";

export default function AccountOrdersPage() {
  const query = useQuery({
    queryKey: ["orders", "list"],
    queryFn: () => orderService.list(1, 50),
    retry: false,
  });
  const orders = query.data?.items ?? [];

  return (
    <div className="flex flex-col gap-5">
      <h2 className="text-2xl font-semibold tracking-tight">Orders</h2>
      {query.isLoading ? (
        <OrderRowsSkeleton rows={5} />
      ) : orders.length === 0 ? (
        <EmptyState
          title="No orders yet"
          description="Your order history will appear here after your first purchase."
          action={
            <Button asChild>
              <Link href="/products">Start shopping</Link>
            </Button>
          }
        />
      ) : (
        <div className="flex flex-col divide-y divide-border rounded-xl border border-border">
          {orders.map((order) => (
            <Link
              key={order.id}
              href={`/account/orders/${order.id}`}
              className="flex items-center justify-between gap-3 p-4 hover:bg-accent"
            >
              <span className="flex flex-col">
                <span className="font-medium">{order.order_number}</span>
                <span className="text-sm text-muted-foreground">
                  {new Date(order.created_at).toLocaleString()} ·{" "}
                  {order.items.reduce((s, i) => s + i.quantity, 0)} items
                </span>
              </span>
              <span className="flex flex-col items-end">
                <span className="font-semibold tabular-nums">
                  {formatUsd(order.pricing.total)}
                </span>
                <span className="text-sm capitalize text-muted-foreground">
                  {order.order_status} · payment {order.payment_status}
                </span>
              </span>
            </Link>
          ))}
        </div>
      )}
    </div>
  );
}
