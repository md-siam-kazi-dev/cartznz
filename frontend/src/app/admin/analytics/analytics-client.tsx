"use client";

import { useMemo, useState } from "react";
import { useQuery } from "@tanstack/react-query";
import { Download } from "lucide-react";
import { CartesianGrid, Line, LineChart, XAxis, YAxis } from "recharts";

import {
  ChartContainer,
  ChartLegend,
  ChartLegendContent,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig,
} from "@/components/ui/chart";

import {
  AdminCard,
  AdminCardHeader,
  AdminCardRow,
  MobileCardList,
} from "@/components/admin/responsive-cards";
import { EmptyState } from "@/components/shared/empty-state";
import {
  ChartBlockSkeleton,
  KpiRowSkeleton,
  TableSkeleton,
} from "@/components/skeletons/admin-skeletons";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { cn, formatUsd } from "@/lib/utils";
import {
  analyticsService,
  downloadAnalyticsCsv,
} from "@/services/analytics.service";
import type {
  ExportType,
  Granularity,
  ProductPerformance,
  RangeParams,
} from "@/types/analytics";

/**
 * Phase 6 analytics (PRD section 6.9). All figures are computed by
 * the Rust analytics APIs — the page never calculates financial
 * metrics itself. Styling follows DESIGN.md section 14 and the
 * Impeccable anti-pattern standard: neutral palette, borders over
 * shadows, no gradients, tabular numerals, Lucide icons only.
 */

const salesChartConfig = {
  gross_sales: { label: "Gross sales", color: "var(--chart-2)" },
  net_revenue: { label: "Net revenue", color: "var(--chart-1)" },
} satisfies ChartConfig;

const PRESETS = [
  { days: 7, label: "7d" },
  { days: 30, label: "30d" },
  { days: 90, label: "90d" },
  { days: 365, label: "12m" },
] as const;

const TABS = [
  { id: "sales", label: "Sales" },
  { id: "products", label: "Products" },
  { id: "customers", label: "Customers" },
  { id: "inventory", label: "Inventory" },
  { id: "coupons", label: "Coupons" },
] as const;

type TabId = (typeof TABS)[number]["id"];

function rangeFor(days: number): RangeParams {
  const fmt = (d: Date) => d.toISOString().slice(0, 10);
  const to = new Date();
  const from = new Date(to.getTime() - (days - 1) * 86_400_000);
  return { from: fmt(from), to: fmt(to) };
}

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

function ExportButton({
  type,
  range,
  granularity,
  label,
}: {
  type: ExportType;
  range: RangeParams;
  granularity?: Granularity;
  label: string;
}) {
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  return (
    <span className="inline-flex items-center gap-2">
      <button
        type="button"
        disabled={busy}
        onClick={async () => {
          setBusy(true);
          setFailed(false);
          try {
            await downloadAnalyticsCsv(type, range, granularity);
          } catch {
            setFailed(true);
          } finally {
            setBusy(false);
          }
        }}
        className="inline-flex items-center gap-1.5 rounded-md border border-border px-3 py-1.5 text-sm font-medium hover:bg-accent/60 disabled:opacity-50"
      >
        <Download className="size-4" />
        {busy ? "Preparing…" : label}
      </button>
      {failed && (
        <span role="alert" className="text-sm text-destructive">
          Export failed — please try again.
        </span>
      )}
    </span>
  );
}

function SectionError({ error }: { error: unknown }) {
  return (
    <EmptyState
      title="Could not load this report"
      description={adminErrorMessage(error)}
    />
  );
}

function SalesSection({ range }: { range: RangeParams }) {
  const [granularity, setGranularity] = useState<Granularity>("day");
  const sales = useQuery({
    queryKey: ["admin", "analytics", "sales", range, granularity],
    queryFn: () => analyticsService.sales(range, granularity),
  });
  const carts = useQuery({
    queryKey: ["admin", "analytics", "carts"],
    queryFn: () => analyticsService.carts(),
  });

  const data = sales.data;
  const chartSummary = useMemo(() => {
    if (!data) return "";
    const best = data.buckets.reduce(
      (max, b) => (b.net_revenue > max.net_revenue ? b : max),
      data.buckets[0] ?? {
        period_start: "—",
        net_revenue: 0,
      },
    );
    return `Net revenue from ${data.from} to ${data.to} totaled ${formatUsd(data.totals.net_revenue)} across ${data.totals.orders} paid orders. The strongest ${data.granularity} period started ${best.period_start} with ${formatUsd(best.net_revenue)} net revenue.`;
  }, [data]);

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center gap-3">
        <div
          className="flex rounded-md border border-border"
          role="group"
          aria-label="Bucket size"
        >
          {(["day", "week", "month"] as Granularity[]).map((g) => (
            <button
              key={g}
              type="button"
              onClick={() => setGranularity(g)}
              aria-pressed={granularity === g}
              className={cn(
                "px-3 py-1.5 text-sm capitalize",
                granularity === g
                  ? "bg-primary font-medium text-primary-foreground"
                  : "text-muted-foreground hover:text-foreground",
                g === "day" && "rounded-l-[7px]",
                g === "month" && "rounded-r-[7px]",
              )}
            >
              {g}
            </button>
          ))}
        </div>
        <div className="ml-auto flex flex-wrap gap-2">
          <ExportButton
            type="sales"
            range={range}
            granularity={granularity}
            label="Export sales CSV"
          />
          <ExportButton type="orders" range={range} label="Export orders CSV" />
        </div>
      </div>

      {sales.isPending ? (
        <>
          <KpiRowSkeleton
            count={6}
            className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3"
          />
          <ChartBlockSkeleton />
        </>
      ) : sales.isError ? (
        <SectionError error={sales.error} />
      ) : data ? (
        <>
          <section
            aria-label="Sales totals"
            className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3"
          >
            <KpiCard title="Gross Sales" value={formatUsd(data.totals.gross_sales)} hint="Payment amounts before refunds" />
            <KpiCard title="Refunds" value={formatUsd(data.totals.refunds)} />
            <KpiCard title="Net Revenue" value={formatUsd(data.totals.net_revenue)} hint="Gross minus refunds" />
            <KpiCard title="Paid Orders" value={data.totals.orders.toLocaleString()} />
            <KpiCard title="Units Sold" value={data.totals.units_sold.toLocaleString()} />
            <KpiCard title="Average Order Value" value={formatUsd(data.totals.average_order_value)} hint="Net revenue per paid order" />
          </section>

          <section
            aria-label="Revenue over time"
            className="rounded-xl border border-border bg-card p-5"
          >
            <div className="mb-4 flex items-baseline justify-between">
              <h2 className="text-base font-semibold">Revenue over time</h2>
              <span className="text-sm text-muted-foreground">
                By {data.granularity}, {data.from} to {data.to}
              </span>
            </div>
            <div className="h-64" role="img" aria-label={chartSummary}>
              <ChartContainer
                config={salesChartConfig}
                className="aspect-auto h-full w-full"
              >
                <LineChart
                  accessibilityLayer
                  data={data.buckets}
                  margin={{ top: 4, right: 8, bottom: 0, left: 8 }}
                >
                  <CartesianGrid vertical={false} />
                  <XAxis
                    dataKey="period_start"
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
                        labelFormatter={(label) => `Period starting ${label}`}
                        formatter={(value) => formatUsd(Number(value ?? 0))}
                      />
                    }
                  />
                  <Line
                    type="monotone"
                    dataKey="gross_sales"
                    stroke="var(--color-gross_sales)"
                    strokeWidth={1.5}
                    dot={false}
                  />
                  <Line
                    type="monotone"
                    dataKey="net_revenue"
                    stroke="var(--color-net_revenue)"
                    strokeWidth={2}
                    dot={false}
                  />
                  <ChartLegend content={<ChartLegendContent />} />
                </LineChart>
              </ChartContainer>
            </div>
            <p className="mt-3 text-sm text-muted-foreground">{chartSummary}</p>
            <details className="mt-3">
              <summary className="cursor-pointer text-sm font-medium">
                View data table
              </summary>
              <div className="mt-3 md:hidden">
                <MobileCardList>
                  {data.buckets.map((b) => (
                    <AdminCard key={b.period_start}>
                      <AdminCardHeader title={b.period_start} />
                      <AdminCardRow label="Gross">
                        {formatUsd(b.gross_sales)}
                      </AdminCardRow>
                      <AdminCardRow label="Refunds">
                        {formatUsd(b.refunds)}
                      </AdminCardRow>
                      <AdminCardRow label="Net">
                        {formatUsd(b.net_revenue)}
                      </AdminCardRow>
                      <AdminCardRow label="Orders">{b.orders}</AdminCardRow>
                      <AdminCardRow label="Units">{b.units_sold}</AdminCardRow>
                    </AdminCard>
                  ))}
                </MobileCardList>
              </div>
              <div className="hidden md:block">
              <div className="mt-3 overflow-x-auto">
                <table className="w-full text-sm">
                  <thead>
                    <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
                      <th className="py-2 pr-4 font-medium">Period</th>
                      <th className="py-2 pr-4 font-medium">Gross</th>
                      <th className="py-2 pr-4 font-medium">Refunds</th>
                      <th className="py-2 pr-4 font-medium">Net</th>
                      <th className="py-2 pr-4 font-medium">Orders</th>
                      <th className="py-2 font-medium">Units</th>
                    </tr>
                  </thead>
                  <tbody>
                    {data.buckets.map((b) => (
                      <tr key={b.period_start} className="border-b border-border last:border-0">
                        <td className="py-2 pr-4 tabular-nums">{b.period_start}</td>
                        <td className="py-2 pr-4 tabular-nums">{formatUsd(b.gross_sales)}</td>
                        <td className="py-2 pr-4 tabular-nums">{formatUsd(b.refunds)}</td>
                        <td className="py-2 pr-4 tabular-nums">{formatUsd(b.net_revenue)}</td>
                        <td className="py-2 pr-4 tabular-nums">{b.orders}</td>
                        <td className="py-2 tabular-nums">{b.units_sold}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              </div>
            </details>
          </section>
        </>
      ) : null}

      {carts.data && (
        <section
          aria-label="Cart insights"
          className="rounded-xl border border-border bg-card p-5"
        >
          <h2 className="text-base font-semibold">Cart insights</h2>
          <p className="mt-1 text-sm text-muted-foreground">
            {carts.data.definition}
          </p>
          <dl className="mt-4 grid grid-cols-2 gap-4 sm:grid-cols-4">
            {[
              ["Carts with items", carts.data.carts_with_items],
              ["Active (last 24h)", carts.data.active_carts],
              ["Abandoned", carts.data.abandoned_carts],
              ["Items in abandoned carts", carts.data.items_in_abandoned_carts],
            ].map(([label, value]) => (
              <div key={label as string}>
                <dt className="text-sm text-muted-foreground">{label}</dt>
                <dd className="mt-0.5 text-xl font-semibold tabular-nums">
                  {Number(value).toLocaleString()}
                </dd>
              </div>
            ))}
          </dl>
        </section>
      )}
    </div>
  );
}

function ProductsSection({ range }: { range: RangeParams }) {
  const [sortKey, setSortKey] = useState<"revenue" | "units_sold">("revenue");
  const products = useQuery({
    queryKey: ["admin", "analytics", "products", range],
    queryFn: () => analyticsService.products(range, 100),
  });
  const items: ProductPerformance[] = useMemo(() => {
    const list = [...(products.data?.items ?? [])];
    list.sort((a, b) =>
      sortKey === "revenue"
        ? b.revenue - a.revenue || b.units_sold - a.units_sold
        : b.units_sold - a.units_sold || b.revenue - a.revenue,
    );
    return list;
  }, [products.data, sortKey]);

  return (
    <div className="flex flex-col gap-4">
      <div className="flex justify-end">
        <ExportButton type="products" range={range} label="Export products CSV" />
      </div>
      {products.isPending ? (
        <TableSkeleton rows={6} cols={6} />
      ) : products.isError ? (
        <SectionError error={products.error} />
      ) : items.length === 0 ? (
        <EmptyState
          title="No product sales in this range"
          description="Products appear here once paid orders containing them are placed."
        />
      ) : (
        <section
          aria-label="Product performance"
          className="overflow-x-auto rounded-xl border border-border bg-card"
        >
          <div className="p-4 md:hidden">
            <MobileCardList>
              {items.map((p) => (
                <AdminCard key={p.product_id}>
                  <AdminCardHeader title={p.name} />
                  <AdminCardRow label="SKU">{p.sku}</AdminCardRow>
                  <AdminCardRow label="Status">{p.status}</AdminCardRow>
                  <AdminCardRow label="Units sold">{p.units_sold}</AdminCardRow>
                  <AdminCardRow label="Revenue">
                    {formatUsd(p.revenue)}
                  </AdminCardRow>
                  <AdminCardRow label="Orders">{p.orders}</AdminCardRow>
                  <AdminCardRow label="Stock now">
                    {p.current_stock === null ? "Untracked" : p.current_stock}
                  </AdminCardRow>
                  <AdminCardRow label="Sell-through">
                    {p.sell_through_percent === null
                      ? "—"
                      : `${p.sell_through_percent.toFixed(2)}%`}
                  </AdminCardRow>
                </AdminCard>
              ))}
            </MobileCardList>
          </div>
          <div className="hidden md:block">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
                <th className="px-5 py-3 font-medium">Product</th>
                <th className="px-5 py-3 font-medium">
                  <button
                    type="button"
                    onClick={() => setSortKey("units_sold")}
                    aria-pressed={sortKey === "units_sold"}
                    className={cn("hover:text-foreground", sortKey === "units_sold" && "font-semibold text-foreground")}
                  >
                    Units sold
                  </button>
                </th>
                <th className="px-5 py-3 font-medium">
                  <button
                    type="button"
                    onClick={() => setSortKey("revenue")}
                    aria-pressed={sortKey === "revenue"}
                    className={cn("hover:text-foreground", sortKey === "revenue" && "font-semibold text-foreground")}
                  >
                    Revenue
                  </button>
                </th>
                <th className="px-5 py-3 font-medium">Orders</th>
                <th className="px-5 py-3 font-medium">Stock now</th>
                <th className="px-5 py-3 font-medium">Sell-through</th>
              </tr>
            </thead>
            <tbody>
              {items.map((p) => (
                <tr key={p.product_id} className="border-b border-border last:border-0 hover:bg-accent/40">
                  <td className="px-5 py-3">
                    <p className="font-medium">{p.name}</p>
                    <p className="text-xs text-muted-foreground tabular-nums">
                      SKU {p.sku} · {p.status}
                    </p>
                  </td>
                  <td className="px-5 py-3 tabular-nums">{p.units_sold}</td>
                  <td className="px-5 py-3 tabular-nums">{formatUsd(p.revenue)}</td>
                  <td className="px-5 py-3 tabular-nums">{p.orders}</td>
                  <td className="px-5 py-3 tabular-nums">
                    {p.current_stock === null ? "Untracked" : p.current_stock}
                  </td>
                  <td className="px-5 py-3 tabular-nums">
                    {p.sell_through_percent === null
                      ? "—"
                      : `${p.sell_through_percent.toFixed(2)}%`}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          </div>
          <p className="border-t border-border px-5 py-3 text-xs text-muted-foreground">
            Revenue is gross item revenue from paid orders; order-level refunds
            are not allocated to individual products (see the Sales tab for net
            revenue).
          </p>
        </section>
      )}
    </div>
  );
}

function CustomersSection({ range }: { range: RangeParams }) {
  const customers = useQuery({
    queryKey: ["admin", "analytics", "customers", range],
    queryFn: () => analyticsService.customers(range),
  });
  const data = customers.data;
  return (
    <div className="flex flex-col gap-6">
      <div className="flex justify-end">
        <ExportButton type="customers" range={range} label="Export customers CSV" />
      </div>
      {customers.isPending ? (
        <>
          <KpiRowSkeleton count={7} />
          <TableSkeleton rows={5} cols={4} />
        </>
      ) : customers.isError ? (
        <SectionError error={customers.error} />
      ) : data ? (
        <>
          <section
            aria-label="Customer metrics"
            className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4"
          >
            <KpiCard title="Total Customers" value={data.total_customers.toLocaleString()} hint="Registered accounts" />
            <KpiCard title="New Customers" value={data.new_customers.toLocaleString()} hint="Registered in this range" />
            <KpiCard title="New Buyers" value={data.new_buyers.toLocaleString()} hint="First paid order in this range" />
            <KpiCard title="Returning Customers" value={data.returning_customers.toLocaleString()} hint="Bought before and in this range" />
            <KpiCard title="Repeat Purchase Rate" value={`${data.repeat_purchase_rate.toFixed(2)}%`} hint="All-time buyers with 2+ paid orders" />
            <KpiCard title="Avg Orders per Customer" value={data.average_orders_per_customer.toFixed(2)} hint="All-time, buyers only" />
            <KpiCard title="Active Customers" value={data.active_customers.toLocaleString()} hint="Paid order in this range" />
          </section>

          <section
            aria-label="Top customers"
            className="overflow-x-auto rounded-xl border border-border bg-card"
          >
            <h2 className="border-b border-border px-5 py-3.5 text-base font-semibold">
              Top customers by spend (all time)
            </h2>
            {data.top_customers.length === 0 ? (
              <p className="px-5 py-6 text-sm text-muted-foreground">
                No paid orders yet.
              </p>
            ) : (
              <>
              <div className="p-4 md:hidden">
                <MobileCardList>
                  {data.top_customers.map((c) => (
                    <AdminCard key={c.user_id}>
                      <AdminCardHeader title={c.name} />
                      <AdminCardRow label="Email">{c.email}</AdminCardRow>
                      <AdminCardRow label="Orders">{c.orders}</AdminCardRow>
                      <AdminCardRow label="Total spent">
                        {formatUsd(c.total_spent)}
                      </AdminCardRow>
                      <AdminCardRow label="Last order">
                        {new Date(c.last_order_at).toLocaleDateString("en-US")}
                      </AdminCardRow>
                    </AdminCard>
                  ))}
                </MobileCardList>
              </div>
              <div className="hidden md:block">
              <table className="w-full text-sm">
                <thead>
                  <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
                    <th className="px-5 py-2.5 font-medium">Customer</th>
                    <th className="px-5 py-2.5 font-medium">Orders</th>
                    <th className="px-5 py-2.5 font-medium">Total spent</th>
                    <th className="px-5 py-2.5 font-medium">Last order</th>
                  </tr>
                </thead>
                <tbody>
                  {data.top_customers.map((c) => (
                    <tr key={c.user_id} className="border-b border-border last:border-0 hover:bg-accent/40">
                      <td className="px-5 py-2.5">
                        <p className="font-medium">{c.name}</p>
                        <p className="text-xs text-muted-foreground">{c.email}</p>
                      </td>
                      <td className="px-5 py-2.5 tabular-nums">{c.orders}</td>
                      <td className="px-5 py-2.5 tabular-nums">{formatUsd(c.total_spent)}</td>
                      <td className="px-5 py-2.5 tabular-nums">
                        {new Date(c.last_order_at).toLocaleDateString("en-US")}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
              </div>
              </>
            )}
          </section>
        </>
      ) : null}
    </div>
  );
}

function InventorySection() {
  const inventory = useQuery({
    queryKey: ["admin", "analytics", "inventory"],
    queryFn: () => analyticsService.inventory(90),
  });
  const data = inventory.data;
  return (
    <div className="flex flex-col gap-6">
      {inventory.isPending ? (
        <>
          <KpiRowSkeleton
            count={6}
            className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3"
          />
          <TableSkeleton rows={5} cols={4} />
        </>
      ) : inventory.isError ? (
        <SectionError error={inventory.error} />
      ) : data ? (
        <>
          <section
            aria-label="Inventory health"
            className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3"
          >
            <KpiCard title="Total SKUs" value={data.total_skus.toLocaleString()} hint="Excluding archived products" />
            <KpiCard title="Units Available" value={data.total_units.toLocaleString()} hint={`${data.reserved_units.toLocaleString()} units reserved`} />
            <KpiCard title="Stock Value" value={formatUsd(data.retail_value)} hint={data.retail_value_basis} />
            <KpiCard title="Low Stock" value={data.low_stock_count.toLocaleString()} hint="Above zero, at or below threshold" />
            <KpiCard title="Out of Stock" value={data.out_of_stock_count.toLocaleString()} hint="Tracked rows with nothing available" />
            <KpiCard title="Dead Stock Products" value={data.dead_stock.length.toLocaleString()} hint={`No paid sale in ${data.dead_stock_days} days`} />
          </section>

          <section
            aria-label="Dead stock"
            className="overflow-x-auto rounded-xl border border-border bg-card"
          >
            <h2 className="border-b border-border px-5 py-3.5 text-base font-semibold">
              Dead stock — capital tied up
            </h2>
            {data.dead_stock.length === 0 ? (
              <p className="px-5 py-6 text-sm text-muted-foreground">
                Every stocked active product has sold within the last{" "}
                {data.dead_stock_days} days.
              </p>
            ) : (
              <>
              <div className="p-4 md:hidden">
                <MobileCardList>
                  {data.dead_stock.map((d) => (
                    <AdminCard key={d.product_id}>
                      <AdminCardHeader title={d.name} />
                      <AdminCardRow label="SKU">{d.sku}</AdminCardRow>
                      <AdminCardRow label="Stock">{d.stock}</AdminCardRow>
                      <AdminCardRow label="Retail value">
                        {formatUsd(d.retail_value)}
                      </AdminCardRow>
                      <AdminCardRow label="Last sale">
                        {d.last_sale_at ?? "Never sold"}
                      </AdminCardRow>
                    </AdminCard>
                  ))}
                </MobileCardList>
              </div>
              <div className="hidden md:block">
              <table className="w-full text-sm">
                <thead>
                  <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
                    <th className="px-5 py-2.5 font-medium">Product</th>
                    <th className="px-5 py-2.5 font-medium">Stock</th>
                    <th className="px-5 py-2.5 font-medium">Retail value</th>
                    <th className="px-5 py-2.5 font-medium">Last sale</th>
                  </tr>
                </thead>
                <tbody>
                  {data.dead_stock.map((d) => (
                    <tr key={d.product_id} className="border-b border-border last:border-0 hover:bg-accent/40">
                      <td className="px-5 py-2.5">
                        <p className="font-medium">{d.name}</p>
                        <p className="text-xs text-muted-foreground tabular-nums">SKU {d.sku}</p>
                      </td>
                      <td className="px-5 py-2.5 tabular-nums">{d.stock}</td>
                      <td className="px-5 py-2.5 tabular-nums">{formatUsd(d.retail_value)}</td>
                      <td className="px-5 py-2.5 tabular-nums">
                        {d.last_sale_at ?? "Never sold"}
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
              </div>
              </>
            )}
          </section>
        </>
      ) : null}
    </div>
  );
}

function CouponsSection({ range }: { range: RangeParams }) {
  const coupons = useQuery({
    queryKey: ["admin", "analytics", "coupons", range],
    queryFn: () => analyticsService.coupons(range),
  });
  const data = coupons.data;
  return (
    <div className="flex flex-col gap-4">
      {coupons.isPending ? (
        <TableSkeleton rows={6} cols={5} />
      ) : coupons.isError ? (
        <SectionError error={coupons.error} />
      ) : data ? (
        <section
          aria-label="Coupon performance"
          className="overflow-x-auto rounded-xl border border-border bg-card"
        >
          <div className="p-4 md:hidden">
            <MobileCardList>
              {data.items.map((c) => (
                <AdminCard key={c.coupon_id}>
                  <AdminCardHeader
                    title={c.code}
                    badge={
                      <span className="inline-flex items-center rounded-full border border-border px-2 py-0.5 text-xs font-medium">
                        {c.is_active ? "Active" : "Inactive"}
                      </span>
                    }
                  />
                  <AdminCardRow label="Redemptions">
                    {c.redemptions}
                  </AdminCardRow>
                  <AdminCardRow label="Discount given">
                    {formatUsd(c.discount_given)}
                  </AdminCardRow>
                  <AdminCardRow label="Coupon order revenue">
                    {formatUsd(c.revenue)}
                  </AdminCardRow>
                </AdminCard>
              ))}
              <AdminCard>
                <AdminCardHeader
                  title={`Totals for ${data.from} to ${data.to}`}
                />
                <AdminCardRow label="Redemptions">
                  {data.total_redemptions}
                </AdminCardRow>
                <AdminCardRow label="Discount given">
                  {formatUsd(data.total_discount_given)}
                </AdminCardRow>
                <AdminCardRow label="Coupon order revenue">
                  {formatUsd(data.total_revenue)}
                </AdminCardRow>
              </AdminCard>
            </MobileCardList>
          </div>
          <div className="hidden md:block">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
                <th className="px-5 py-3 font-medium">Code</th>
                <th className="px-5 py-3 font-medium">Status</th>
                <th className="px-5 py-3 font-medium">Redemptions</th>
                <th className="px-5 py-3 font-medium">Discount given</th>
                <th className="px-5 py-3 font-medium">Coupon order revenue</th>
              </tr>
            </thead>
            <tbody>
              {data.items.map((c) => (
                <tr key={c.coupon_id} className="border-b border-border last:border-0 hover:bg-accent/40">
                  <td className="px-5 py-3 font-medium tabular-nums">{c.code}</td>
                  <td className="px-5 py-3">
                    <span className="inline-flex items-center rounded-full border border-border px-2 py-0.5 text-xs font-medium">
                      {c.is_active ? "Active" : "Inactive"}
                    </span>
                  </td>
                  <td className="px-5 py-3 tabular-nums">{c.redemptions}</td>
                  <td className="px-5 py-3 tabular-nums">{formatUsd(c.discount_given)}</td>
                  <td className="px-5 py-3 tabular-nums">{formatUsd(c.revenue)}</td>
                </tr>
              ))}
              <tr className="bg-accent/40 font-medium">
                <td className="px-5 py-3" colSpan={2}>
                  Totals for {data.from} to {data.to}
                </td>
                <td className="px-5 py-3 tabular-nums">{data.total_redemptions}</td>
                <td className="px-5 py-3 tabular-nums">{formatUsd(data.total_discount_given)}</td>
                <td className="px-5 py-3 tabular-nums">{formatUsd(data.total_revenue)}</td>
              </tr>
            </tbody>
          </table>
          </div>
          <p className="border-t border-border px-5 py-3 text-xs text-muted-foreground">
            Revenue is the full total of orders that redeemed the coupon in the
            range — not incremental revenue caused by the coupon.
          </p>
        </section>
      ) : null}
    </div>
  );
}

export function AnalyticsClient() {
  const [presetDays, setPresetDays] = useState<number>(30);
  const [tab, setTab] = useState<TabId>("sales");
  const range = useMemo(() => rangeFor(presetDays), [presetDays]);

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="text-2xl font-semibold tracking-tight">Analytics</h1>
        <div
          className="flex rounded-md border border-border"
          role="group"
          aria-label="Reporting period"
        >
          {PRESETS.map((preset, i) => (
            <button
              key={preset.days}
              type="button"
              onClick={() => setPresetDays(preset.days)}
              aria-pressed={presetDays === preset.days}
              className={cn(
                "px-3 py-1.5 text-sm tabular-nums",
                presetDays === preset.days
                  ? "bg-primary font-medium text-primary-foreground"
                  : "text-muted-foreground hover:text-foreground",
                i === 0 && "rounded-l-[7px]",
                i === PRESETS.length - 1 && "rounded-r-[7px]",
              )}
            >
              {preset.label}
            </button>
          ))}
        </div>
      </div>
      <p className="-mt-3 text-sm text-muted-foreground">
        Showing {range.from} to {range.to} (UTC) unless a section says
        otherwise. Inventory and cart figures describe the current state.
      </p>

      <div className="flex gap-1 border-b border-border" role="tablist" aria-label="Analytics reports">
        {TABS.map((t) => (
          <button
            key={t.id}
            type="button"
            role="tab"
            aria-selected={tab === t.id}
            onClick={() => setTab(t.id)}
            className={cn(
              "-mb-px border-b-2 px-3 py-2 text-sm",
              tab === t.id
                ? "border-primary font-medium text-foreground"
                : "border-transparent text-muted-foreground hover:text-foreground",
            )}
          >
            {t.label}
          </button>
        ))}
      </div>

      {tab === "sales" && <SalesSection range={range} />}
      {tab === "products" && <ProductsSection range={range} />}
      {tab === "customers" && <CustomersSection range={range} />}
      {tab === "inventory" && <InventorySection />}
      {tab === "coupons" && <CouponsSection range={range} />}
    </div>
  );
}
