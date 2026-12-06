"use client";

import { useMemo, useState } from "react";
import Link from "next/link";
import { useQuery } from "@tanstack/react-query";
import { CartesianGrid, Line, LineChart, XAxis, YAxis } from "recharts";

import {
  ChartContainer,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig,
} from "@/components/ui/chart";

import {
  AdminCard,
  AdminCardActions,
  AdminCardHeader,
  AdminCardRow,
  MobileCardList,
} from "@/components/admin/responsive-cards";
import { EmptyState } from "@/components/shared/empty-state";
import { Button } from "@/components/ui/button";
import { AdminOverviewSkeleton } from "@/components/skeletons/admin-skeletons";
import { OrderStatusBadge, PaymentStatusBadge } from "@/components/admin/status-badge";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { formatUsd } from "@/lib/utils";
import { adminService } from "@/services/admin.service";
import { cn } from "@/lib/utils";

const PERIODS = [7, 30, 90] as const;

const revenueChartConfig = {
  revenue: { label: "Revenue", color: "var(--chart-1)" },
} satisfies ChartConfig;

function KpiCard({
  title,
  value,
  hint,
}: {
  title: string;
  value: string;
  hint?: string;
}) {
  return (
    <div className="rounded-xl border border-border bg-card p-5">
      <p className="text-sm text-muted-foreground">{title}</p>
      <p className="mt-1.5 text-2xl font-semibold tabular-nums tracking-tight">
        {value}
      </p>
      {hint && <p className="mt-1 text-xs text-muted-foreground">{hint}</p>}
    </div>
  );
}

export default function AdminOverviewPage() {
  const [days, setDays] = useState<number>(30);
  const overview = useQuery({
    queryKey: ["admin", "overview", days],
    queryFn: () => adminService.overview(days),
  });

  const data = overview.data;
  const chartSummary = useMemo(() => {
    if (!data) return "";
    const total = data.revenue_series.reduce((sum, p) => sum + p.revenue, 0);
    const best = data.revenue_series.reduce(
      (max, p) => (p.revenue > max.revenue ? p : max),
      data.revenue_series[0] ?? { date: "—", revenue: 0, orders: 0 },
    );
    return `Revenue over the last ${data.days} days totaled ${formatUsd(total)}. The highest-revenue day was ${best.date} with ${formatUsd(best.revenue)}.`;
  }, [data]);

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="text-2xl font-semibold tracking-tight">Overview</h1>
        <div
          className="flex rounded-md border border-border"
          role="group"
          aria-label="Reporting period"
        >
          {PERIODS.map((period) => (
            <button
              key={period}
              type="button"
              onClick={() => setDays(period)}
              aria-pressed={days === period}
              className={cn(
                "px-3 py-1.5 text-sm tabular-nums",
                days === period
                  ? "bg-primary font-medium text-primary-foreground"
                  : "text-muted-foreground hover:text-foreground",
                period === PERIODS[0] && "rounded-l-[7px]",
                period === PERIODS[PERIODS.length - 1] && "rounded-r-[7px]",
              )}
            >
              {period}d
            </button>
          ))}
        </div>
      </div>

      {overview.isPending ? (
        <AdminOverviewSkeleton />
      ) : overview.isError ? (
        <EmptyState
          title="Could not load the dashboard"
          description={adminErrorMessage(overview.error)}
        />
      ) : data ? (
        <>
          <section
            aria-label="Key metrics"
            className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4"
          >
            <KpiCard
              title="Total Revenue"
              value={formatUsd(data.total_revenue)}
              hint="Net of refunds, all time"
            />
            <KpiCard
              title="Total Orders"
              value={data.total_orders.toLocaleString()}
              hint="Excluding cancelled orders"
            />
            <KpiCard
              title="Total Customers"
              value={data.total_customers.toLocaleString()}
            />
            <KpiCard
              title="Total Products"
              value={data.total_products.toLocaleString()}
              hint="Active products"
            />
          </section>

          <section
            aria-label="Secondary metrics"
            className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4"
          >
            <KpiCard
              title="Pending Orders"
              value={data.pending_orders.toLocaleString()}
              hint="Awaiting confirmation"
            />
            <KpiCard
              title="Units Sold"
              value={data.units_sold.toLocaleString()}
              hint="From paid orders"
            />
            <KpiCard
              title="Average Order Value"
              value={formatUsd(data.average_order_value)}
              hint={`Across ${data.paid_orders} paid orders`}
            />
            <KpiCard
              title="Low Stock Products"
              value={data.low_stock_count.toLocaleString()}
              hint="At or below threshold"
            />
          </section>

          <section
            aria-label="Revenue chart"
            className="rounded-xl border border-border bg-card p-5"
          >
            <div className="mb-4 flex items-baseline justify-between">
              <h2 className="text-base font-semibold">Revenue</h2>
              <span className="text-sm text-muted-foreground">
                Last {data.days} days, by payment day (net of refunds)
              </span>
            </div>
            <div className="h-64" role="img" aria-label={chartSummary}>
              <ChartContainer
                config={revenueChartConfig}
                className="aspect-auto h-full w-full"
              >
                <LineChart
                  accessibilityLayer
                  data={data.revenue_series}
                  margin={{ top: 4, right: 8, bottom: 0, left: 8 }}
                >
                  <CartesianGrid vertical={false} />
                  <XAxis
                    dataKey="date"
                    tickLine={false}
                    axisLine={false}
                    tickMargin={8}
                    tick={{ fontSize: 11 }}
                    tickFormatter={(value: string) => value.slice(5)}
                    minTickGap={24}
                  />
                  <YAxis
                    tickLine={false}
                    axisLine={false}
                    tick={{ fontSize: 11 }}
                    tickFormatter={(value: number) =>
                      `$${(value / 100).toLocaleString()}`
                    }
                    width={72}
                  />
                  <ChartTooltip
                    content={
                      <ChartTooltipContent
                        labelFormatter={(label) => `Date: ${label}`}
                        formatter={(value) => formatUsd(Number(value ?? 0))}
                      />
                    }
                  />
                  <Line
                    dataKey="revenue"
                    type="monotone"
                    stroke="var(--color-revenue)"
                    strokeWidth={2}
                    dot={false}
                  />
                </LineChart>
              </ChartContainer>
            </div>
            <p className="mt-3 text-sm text-muted-foreground">{chartSummary}</p>
          </section>

          <div className="grid grid-cols-1 gap-4 xl:grid-cols-3">
            <section
              aria-label="Recent orders"
              className="rounded-xl border border-border bg-card xl:col-span-2"
            >
              <div className="flex items-center justify-between border-b border-border px-5 py-3.5">
                <h2 className="text-base font-semibold">Recent orders</h2>
                <Link
                  href="/admin/orders"
                  className="text-sm font-medium hover:underline"
                >
                  View all
                </Link>
              </div>
              {data.recent_orders.length === 0 ? (
                <p className="px-5 py-6 text-sm text-muted-foreground">
                  No orders yet.
                </p>
              ) : (
                <>
                <div className="px-5 py-4 md:hidden">
                  <MobileCardList>
                    {data.recent_orders.map((order) => (
                      <AdminCard key={order.id}>
                        <AdminCardHeader
                          title={order.order_number}
                          badge={
                            <OrderStatusBadge status={order.order_status} />
                          }
                        />
                        <AdminCardRow label="Customer">
                          {order.customer_name}
                        </AdminCardRow>
                        <AdminCardRow label="Date">
                          {new Date(order.created_at).toLocaleDateString()}
                        </AdminCardRow>
                        <AdminCardRow label="Total">
                          {formatUsd(order.total)}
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
                </div>
                <div className="hidden md:block">
                <div className="overflow-x-auto">
                  <table className="w-full text-sm">
                    <thead>
                      <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
                        <th className="px-5 py-2.5 font-medium">Order</th>
                        <th className="px-5 py-2.5 font-medium">Customer</th>
                        <th className="px-5 py-2.5 font-medium">Total</th>
                        <th className="px-5 py-2.5 font-medium">Payment</th>
                        <th className="px-5 py-2.5 font-medium">Status</th>
                      </tr>
                    </thead>
                    <tbody>
                      {data.recent_orders.map((order) => (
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
                          <td className="px-5 py-2.5">{order.customer_name}</td>
                          <td className="px-5 py-2.5 tabular-nums">
                            {formatUsd(order.total)}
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
                </>
              )}
            </section>

            <div className="flex flex-col gap-4">
              <section
                aria-label="Best-selling products"
                className="rounded-xl border border-border bg-card"
              >
                <h2 className="border-b border-border px-5 py-3.5 text-base font-semibold">
                  Best sellers
                </h2>
                {data.best_selling_products.length === 0 ? (
                  <p className="px-5 py-6 text-sm text-muted-foreground">
                    No paid orders yet.
                  </p>
                ) : (
                  <ul className="divide-y divide-border">
                    {data.best_selling_products.map((product) => (
                      <li
                        key={product.product_id}
                        className="flex items-center gap-3 px-5 py-3"
                      >
                        <div className="min-w-0 flex-1">
                          <p className="truncate text-sm font-medium">
                            {product.name}
                          </p>
                          <p className="text-xs text-muted-foreground tabular-nums">
                            {product.units} units sold
                          </p>
                        </div>
                        <span className="text-sm font-medium tabular-nums">
                          {formatUsd(product.revenue)}
                        </span>
                      </li>
                    ))}
                  </ul>
                )}
              </section>

              <section
                aria-label="Low stock alerts"
                className="rounded-xl border border-border bg-card"
              >
                <div className="flex items-center justify-between border-b border-border px-5 py-3.5">
                  <h2 className="text-base font-semibold">Low stock</h2>
                  <Link
                    href="/admin/inventory"
                    className="text-sm font-medium hover:underline"
                  >
                    Manage inventory
                  </Link>
                </div>
                {data.low_stock.length === 0 ? (
                  <p className="px-5 py-6 text-sm text-muted-foreground">
                    Nothing is at its low-stock threshold.
                  </p>
                ) : (
                  <ul className="divide-y divide-border">
                    {data.low_stock.map((row) => (
                      <li
                        key={`${row.product_id}-${row.variant_id ?? "base"}`}
                        className="flex items-center justify-between gap-3 px-5 py-3"
                      >
                        <div className="min-w-0">
                          <p className="truncate text-sm font-medium">
                            {row.product_name}
                            {row.variant_name ? ` — ${row.variant_name}` : ""}
                          </p>
                          <p className="text-xs text-muted-foreground tabular-nums">
                            SKU {row.sku}
                          </p>
                        </div>
                        <span className="text-sm tabular-nums">
                          <span className="font-medium">{row.available}</span>
                          <span className="text-muted-foreground">
                            {" "}
                            available
                          </span>
                        </span>
                      </li>
                    ))}
                  </ul>
                )}
              </section>
            </div>
          </div>
        </>
      ) : null}
    </div>
  );
}
