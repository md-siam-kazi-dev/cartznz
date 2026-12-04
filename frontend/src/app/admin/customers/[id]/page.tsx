"use client";

import { Suspense, use, useState } from "react";
import Link from "next/link";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import {
  AdminCard,
  AdminCardActions,
  AdminCardHeader,
  AdminCardRow,
  MobileCardList,
} from "@/components/admin/responsive-cards";
import { EmptyState } from "@/components/shared/empty-state";
import { AdminDetailSkeleton } from "@/components/skeletons/admin-skeletons";
import { Button } from "@/components/ui/button";
import { Pagination } from "@/components/admin/pagination";
import {
  OrderStatusBadge,
  PaymentStatusBadge,
} from "@/components/admin/status-badge";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { formatUsd } from "@/lib/utils";
import { adminService } from "@/services/admin.service";

export default function AdminCustomerDetailPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  return (
    <Suspense
      fallback={<AdminDetailSkeleton />}
    >
      <CustomerDetail params={params} />
    </Suspense>
  );
}

function CustomerDetail({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);
  const queryClient = useQueryClient();
  const [ordersPage, setOrdersPage] = useState(1);
  const [toggling, setToggling] = useState(false);

  const customerQuery = useQuery({
    queryKey: ["admin", "customer", id, ordersPage],
    queryFn: () => adminService.getCustomer(id, ordersPage),
  });
  const customer = customerQuery.data;

  async function onToggleStatus() {
    if (!customer) return;
    const blocking = customer.is_active;
    const message = blocking
      ? `Block ${customer.name}? They will be signed out everywhere and cannot place orders until unblocked.`
      : `Unblock ${customer.name}? They will be able to sign in and order again.`;
    if (!window.confirm(message)) return;
    setToggling(true);
    try {
      await adminService.setCustomerStatus(id, !blocking);
      toast.success(blocking ? "Customer blocked" : "Customer unblocked");
      queryClient.invalidateQueries({ queryKey: ["admin", "customer", id] });
      queryClient.invalidateQueries({ queryKey: ["admin", "customers"] });
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setToggling(false);
    }
  }

  if (customerQuery.isPending) {
    return <AdminDetailSkeleton />;
  }
  if (customerQuery.isError || !customer) {
    return (
      <EmptyState
        title="Could not load this customer"
        description={adminErrorMessage(customerQuery.error)}
      />
    );
  }

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center gap-3">
        <Link
          href="/admin/customers"
          className="text-sm text-muted-foreground hover:text-foreground"
        >
          ← Customers
        </Link>
        <h1 className="text-2xl font-semibold tracking-tight">{customer.name}</h1>
        <span
          className={
            customer.is_active
              ? "inline-flex items-center rounded-full border border-green-200 bg-green-50 px-2 py-0.5 text-xs font-medium text-green-900"
              : "inline-flex items-center rounded-full border border-red-200 bg-red-50 px-2 py-0.5 text-xs font-medium text-red-900"
          }
        >
          {customer.is_active ? "Active" : "Blocked"}
        </span>
      </div>

      <div className="grid grid-cols-1 gap-4 lg:grid-cols-3">
        <section className="rounded-xl border border-border bg-card">
          <h2 className="border-b border-border px-5 py-3.5 text-base font-semibold">
            Profile
          </h2>
          <dl className="flex flex-col gap-2 px-5 py-4 text-sm">
            <div className="flex justify-between gap-3">
              <dt className="text-muted-foreground">Email</dt>
              <dd className="break-all">{customer.email}</dd>
            </div>
            <div className="flex justify-between gap-3">
              <dt className="text-muted-foreground">Phone</dt>
              <dd className="tabular-nums">{customer.phone ?? "—"}</dd>
            </div>
            <div className="flex justify-between gap-3">
              <dt className="text-muted-foreground">Email verified</dt>
              <dd>{customer.email_verified ? "Yes" : "No"}</dd>
            </div>
            <div className="flex justify-between gap-3">
              <dt className="text-muted-foreground">Joined</dt>
              <dd className="tabular-nums">
                {new Date(customer.created_at).toLocaleDateString()}
              </dd>
            </div>
            <div className="flex justify-between gap-3">
              <dt className="text-muted-foreground">Saved addresses</dt>
              <dd className="tabular-nums">{customer.addresses_count}</dd>
            </div>
          </dl>
          <div className="border-t border-border px-5 py-4">
            <Button
              variant={customer.is_active ? "destructive" : "default"}
              onClick={onToggleStatus}
              disabled={toggling}
            >
              {toggling
                ? "Updating…"
                : customer.is_active
                  ? "Block customer"
                  : "Unblock customer"}
            </Button>
            {customer.is_active && (
              <p className="mt-2 text-xs text-muted-foreground">
                Blocking signs the customer out on all devices immediately.
              </p>
            )}
          </div>
        </section>

        <section className="rounded-xl border border-border bg-card lg:col-span-2">
          <h2 className="border-b border-border px-5 py-3.5 text-base font-semibold">
            Order history
          </h2>
          <div className="flex flex-wrap gap-6 px-5 py-4 text-sm">
            <p>
              <span className="text-muted-foreground">Orders: </span>
              <span className="font-medium tabular-nums">
                {customer.order_count}
              </span>
            </p>
            <p>
              <span className="text-muted-foreground">Paid orders: </span>
              <span className="font-medium tabular-nums">
                {customer.paid_order_count}
              </span>
            </p>
            <p>
              <span className="text-muted-foreground">Total spent: </span>
              <span className="font-medium tabular-nums">
                {formatUsd(customer.total_spent)}
              </span>
            </p>
          </div>
          {customer.orders.items.length === 0 ? (
            <p className="border-t border-border px-5 py-6 text-sm text-muted-foreground">
              This customer has not placed any orders yet.
            </p>
          ) : (
            <>
              <div className="border-t border-border px-5 py-4 md:hidden">
                <MobileCardList>
                  {customer.orders.items.map((order) => (
                    <AdminCard key={order.id}>
                      <AdminCardHeader
                        title={order.order_number}
                        badge={<OrderStatusBadge status={order.order_status} />}
                      />
                      <AdminCardRow label="Date">
                        {new Date(order.created_at).toLocaleDateString()}
                      </AdminCardRow>
                      <AdminCardRow label="Total">
                        {formatUsd(order.pricing.total)}
                      </AdminCardRow>
                      <AdminCardRow label="Payment">
                        <PaymentStatusBadge status={order.payment_status} />
                      </AdminCardRow>
                      <AdminCardActions>
                        <Button asChild variant="outline" size="sm">
                          <Link href={`/admin/orders/${order.id}`}>
                            View order
                          </Link>
                        </Button>
                      </AdminCardActions>
                    </AdminCard>
                  ))}
                </MobileCardList>
              </div>
              <div className="hidden md:block">
              <div className="overflow-x-auto border-t border-border">
                <table className="w-full text-sm">
                  <thead>
                    <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
                      <th className="px-5 py-2.5 font-medium">Order</th>
                      <th className="px-5 py-2.5 font-medium">Date</th>
                      <th className="px-5 py-2.5 font-medium">Total</th>
                      <th className="px-5 py-2.5 font-medium">Payment</th>
                      <th className="px-5 py-2.5 font-medium">Status</th>
                    </tr>
                  </thead>
                  <tbody>
                    {customer.orders.items.map((order) => (
                      <tr
                        key={order.id}
                        className="border-b border-border last:border-0 hover:bg-accent/40"
                      >
                        <td className="px-5 py-2.5">
                          <Link
                            href={`/admin/orders/${order.id}`}
                            className="font-medium tabular-nums hover:underline"
                          >
                            {order.order_number}
                          </Link>
                        </td>
                        <td className="px-5 py-2.5 tabular-nums">
                          {new Date(order.created_at).toLocaleDateString()}
                        </td>
                        <td className="px-5 py-2.5 tabular-nums">
                          {formatUsd(order.pricing.total)}
                        </td>
                        <td className="px-5 py-2.5">
                          <PaymentStatusBadge status={order.payment_status} />
                        </td>
                        <td className="px-5 py-2.5">
                          <OrderStatusBadge status={order.order_status} />
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              </div>
              <div className="px-5 py-3">
                <Pagination meta={customer.orders.pagination} onPage={setOrdersPage} />
              </div>
            </>
          )}
        </section>
      </div>
    </div>
  );
}
