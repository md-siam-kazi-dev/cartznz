"use client";

import Link from "next/link";
import { useQuery } from "@tanstack/react-query";

import { EmptyState } from "@/components/shared/empty-state";
import { OrderRowsSkeleton } from "@/components/skeletons/commerce-skeletons";
import { Button } from "@/components/ui/button";
import { useCurrentUser } from "@/hooks/use-current-user";
import { formatUsd } from "@/lib/utils";
import { addressService } from "@/services/address.service";
import { orderService } from "@/services/order.service";

export default function AccountOverviewPage() {
  const { data: user } = useCurrentUser();
  const ordersQuery = useQuery({
    queryKey: ["orders", "recent"],
    queryFn: () => orderService.list(1, 5),
    retry: false,
  });
  const addressesQuery = useQuery({
    queryKey: ["addresses"],
    queryFn: () => addressService.list(),
    retry: false,
  });

  const recent = ordersQuery.data?.items ?? [];
  const defaultAddress = addressesQuery.data?.find((a) => a.is_default);

  return (
    <div className="flex flex-col gap-6">
      <div>
        <h2 className="text-2xl font-semibold tracking-tight">
          Welcome{user ? `, ${user.name}` : ""}
        </h2>
        {user && <p className="text-sm text-muted-foreground">{user.email}</p>}
      </div>

      <div className="grid gap-4 sm:grid-cols-3">
        <div className="rounded-xl border border-border p-4">
          <p className="text-sm text-muted-foreground">Total orders</p>
          <p className="text-2xl font-semibold tabular-nums">
            {ordersQuery.data?.pagination.total_items ?? "—"}
          </p>
        </div>
        <div className="rounded-xl border border-border p-4">
          <p className="text-sm text-muted-foreground">Default address</p>
          <p className="text-sm font-medium">
            {defaultAddress
              ? `${defaultAddress.city}, ${defaultAddress.country}`
              : "None set"}
          </p>
        </div>
        <div className="rounded-xl border border-border p-4">
          <p className="text-sm text-muted-foreground">Account type</p>
          <p className="text-sm font-medium capitalize">{user?.role ?? "—"}</p>
        </div>
      </div>

      <div>
        <div className="mb-3 flex items-center justify-between">
          <h3 className="text-lg font-semibold">Recent orders</h3>
          <Button asChild variant="outline" size="sm">
            <Link href="/account/orders">View all</Link>
          </Button>
        </div>
        {ordersQuery.isLoading ? (
          <OrderRowsSkeleton rows={3} />
        ) : recent.length === 0 ? (
          <EmptyState
            title="No orders yet"
            description="When you place an order it will show up here."
            action={
              <Button asChild>
                <Link href="/products">Start shopping</Link>
              </Button>
            }
          />
        ) : (
          <div className="flex flex-col divide-y divide-border rounded-xl border border-border">
            {recent.map((order) => (
              <Link
                key={order.id}
                href={`/account/orders/${order.id}`}
                className="flex items-center justify-between gap-3 p-4 hover:bg-accent"
              >
                <span className="flex flex-col">
                  <span className="font-medium">{order.order_number}</span>
                  <span className="text-sm text-muted-foreground">
                    {new Date(order.created_at).toLocaleDateString()} ·{" "}
                    {order.items.reduce((s, i) => s + i.quantity, 0)} items
                  </span>
                </span>
                <span className="flex flex-col items-end">
                  <span className="font-semibold tabular-nums">
                    {formatUsd(order.pricing.total)}
                  </span>
                  <span className="text-sm capitalize text-muted-foreground">
                    {order.order_status} · {order.payment_status}
                  </span>
                </span>
              </Link>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}
