"use client";

import { useState } from "react";
import Link from "next/link";
import { useQuery } from "@tanstack/react-query";

import {
  AdminCard,
  AdminCardActions,
  AdminCardHeader,
  AdminCardRow,
  MobileCardList,
} from "@/components/admin/responsive-cards";
import { EmptyState } from "@/components/shared/empty-state";
import { TableSkeleton } from "@/components/skeletons/admin-skeletons";
import { Button } from "@/components/ui/button";
import { Pagination } from "@/components/admin/pagination";
import {
  OrderStatusBadge,
  PaymentStatusBadge,
} from "@/components/admin/status-badge";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { formatUsd } from "@/lib/utils";
import { adminService } from "@/services/admin.service";

const ORDER_STATUSES = [
  "pending",
  "confirmed",
  "processing",
  "shipped",
  "delivered",
  "cancelled",
  "returned",
  "refunded",
];

const PAYMENT_STATUSES = [
  "pending",
  "paid",
  "failed",
  "refunded",
  "partially_refunded",
];

const inputClass =
  "h-10 rounded-md border border-input bg-background px-3 text-sm";

export default function AdminOrdersPage() {
  const [search, setSearch] = useState("");
  const [orderStatus, setOrderStatus] = useState("");
  const [paymentStatus, setPaymentStatus] = useState("");
  const [from, setFrom] = useState("");
  const [to, setTo] = useState("");
  const [page, setPage] = useState(1);

  const orders = useQuery({
    queryKey: [
      "admin",
      "orders",
      { search, orderStatus, paymentStatus, from, to, page },
    ],
    queryFn: () =>
      adminService.listOrders({
        q: search || undefined,
        order_status: orderStatus || undefined,
        payment_status: paymentStatus || undefined,
        from: from || undefined,
        to: to || undefined,
        page,
        limit: 20,
      }),
  });

  function resetPage(update: () => void) {
    update();
    setPage(1);
  }

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-2xl font-semibold tracking-tight">Orders</h1>

      <div className="flex flex-wrap gap-3">
        <input
          type="search"
          value={search}
          onChange={(e) => resetPage(() => setSearch(e.target.value))}
          placeholder="Search order #, name, email, phone…"
          aria-label="Search orders"
          className={`${inputClass} w-72`}
        />
        <select
          value={orderStatus}
          onChange={(e) => resetPage(() => setOrderStatus(e.target.value))}
          aria-label="Filter by order status"
          className={inputClass}
        >
          <option value="">All order statuses</option>
          {ORDER_STATUSES.map((s) => (
            <option key={s} value={s}>
              {s.replace(/_/g, " ")}
            </option>
          ))}
        </select>
        <select
          value={paymentStatus}
          onChange={(e) => resetPage(() => setPaymentStatus(e.target.value))}
          aria-label="Filter by payment status"
          className={inputClass}
        >
          <option value="">All payment statuses</option>
          {PAYMENT_STATUSES.map((s) => (
            <option key={s} value={s}>
              {s.replace(/_/g, " ")}
            </option>
          ))}
        </select>
        <label className="flex items-center gap-2 text-sm text-muted-foreground">
          From
          <input
            type="date"
            value={from}
            onChange={(e) => resetPage(() => setFrom(e.target.value))}
            aria-label="Orders from date"
            className={inputClass}
          />
        </label>
        <label className="flex items-center gap-2 text-sm text-muted-foreground">
          To
          <input
            type="date"
            value={to}
            onChange={(e) => resetPage(() => setTo(e.target.value))}
            aria-label="Orders to date"
            className={inputClass}
          />
        </label>
      </div>

      {orders.isPending ? (
        <TableSkeleton rows={8} cols={7} />
      ) : orders.isError ? (
        <EmptyState
          title="Could not load orders"
          description={adminErrorMessage(orders.error)}
        />
      ) : orders.data.items.length === 0 ? (
        <EmptyState
          title="No orders found"
          description="Try a different search or filter combination."
        />
      ) : (
        <>
          <MobileCardList>
            {orders.data.items.map((order) => (
              <AdminCard key={order.id}>
                <AdminCardHeader
                  title={order.order_number}
                  badge={<OrderStatusBadge status={order.order_status} />}
                />
                <AdminCardRow label="Customer">
                  {order.customer_name}
                </AdminCardRow>
                <AdminCardRow label="Date">
                  {new Date(order.created_at).toLocaleDateString()}
                </AdminCardRow>
                <AdminCardRow label="Items">
                  {order.items.reduce((sum, i) => sum + i.quantity, 0)}
                </AdminCardRow>
                <AdminCardRow label="Total">
                  {formatUsd(order.pricing.total)}
                </AdminCardRow>
                <AdminCardRow label="Payment">
                  <PaymentStatusBadge status={order.payment_status} />
                </AdminCardRow>
                <AdminCardActions>
                  <Button asChild variant="outline" size="sm">
                    <Link href={`/admin/orders/${order.id}`}>View</Link>
                  </Button>
                </AdminCardActions>
              </AdminCard>
            ))}
          </MobileCardList>
          <div className="hidden md:block">
          <div className="overflow-x-auto rounded-xl border border-border bg-card">
            <table className="w-full text-sm">
              <thead>
                <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
                  <th className="px-4 py-3 font-medium">Order</th>
                  <th className="px-4 py-3 font-medium">Customer</th>
                  <th className="px-4 py-3 font-medium">Date</th>
                  <th className="px-4 py-3 font-medium">Items</th>
                  <th className="px-4 py-3 font-medium">Total</th>
                  <th className="px-4 py-3 font-medium">Payment</th>
                  <th className="px-4 py-3 font-medium">Status</th>
                </tr>
              </thead>
              <tbody>
                {orders.data.items.map((order) => (
                  <tr
                    key={order.id}
                    className="border-b border-border last:border-0 hover:bg-accent/40"
                  >
                    <td className="px-4 py-3">
                      <Link
                        href={`/admin/orders/${order.id}`}
                        className="font-medium tabular-nums hover:underline"
                      >
                        {order.order_number}
                      </Link>
                    </td>
                    <td className="px-4 py-3">
                      <div>{order.customer_name}</div>
                      <div className="text-xs text-muted-foreground">
                        {order.customer_email}
                      </div>
                    </td>
                    <td className="px-4 py-3 whitespace-nowrap tabular-nums">
                      {new Date(order.created_at).toLocaleDateString()}
                    </td>
                    <td className="px-4 py-3 tabular-nums">
                      {order.items.reduce((sum, i) => sum + i.quantity, 0)}
                    </td>
                    <td className="px-4 py-3 font-medium tabular-nums">
                      {formatUsd(order.pricing.total)}
                    </td>
                    <td className="px-4 py-3">
                      <PaymentStatusBadge status={order.payment_status} />
                    </td>
                    <td className="px-4 py-3">
                      <OrderStatusBadge status={order.order_status} />
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          </div>
          <Pagination meta={orders.data.pagination} onPage={setPage} />
        </>
      )}
    </div>
  );
}
