import { Skeleton } from "@/components/ui/skeleton";
import { cn } from "@/lib/utils";

/**
 * Admin and form skeletons. Admin pages share one visual language —
 * bordered cards, px-4 py-3 table cells, 2xl page titles — and these
 * composites mirror that geometry exactly, built only from the
 * shared Skeleton primitive.
 */

/** A bordered data table: muted header row plus `rows` body rows of
 *  `cols` cells, matching the admin list tables (px-4 py-3 cells). */
export function TableSkeleton({
  rows = 6,
  cols = 5,
  className,
}: {
  rows?: number;
  cols?: number;
  className?: string;
}) {
  return (
    <>
      <div className="flex flex-col gap-3 md:hidden" aria-hidden="true">
        {Array.from({ length: 3 }, (_, i) => (
          <div
            key={i}
            className="flex flex-col gap-3 rounded-xl border border-border bg-card p-4"
          >
            <div className="flex items-center justify-between gap-3">
              <Skeleton className="h-4 w-32" />
              <Skeleton className="h-5 w-16 rounded-full" />
            </div>
            {Array.from({ length: 3 }, (_, r) => (
              <div key={r} className="flex items-center justify-between gap-4">
                <Skeleton className="h-3.5 w-16" />
                <Skeleton className="h-3.5 w-20" />
              </div>
            ))}
          </div>
        ))}
      </div>
      <div className="hidden md:block">
    <div
      role="status"
      aria-label="Loading table"
      className={cn(
        "overflow-x-auto rounded-xl border border-border bg-card",
        className,
      )}
    >
      <span className="sr-only">Loading…</span>
      <table className="w-full text-sm">
        <thead>
          <tr className="border-b border-border bg-muted/60">
            {Array.from({ length: cols }, (_, i) => (
              <th key={i} className="px-4 py-3">
                <Skeleton className="h-3 w-16" />
              </th>
            ))}
          </tr>
        </thead>
        <tbody className="divide-y divide-border">
          {Array.from({ length: rows }, (_, r) => (
            <tr key={r}>
              {Array.from({ length: cols }, (_, c) => (
                <td key={c} className="px-4 py-3">
                  <Skeleton className={cn("h-4", c === 0 ? "w-32" : "w-16")} />
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
      </div>
    </>
  );
}

/** One KPI card, mirroring the admin overview/analytics KpiCard
 *  (rounded-xl border bg-card p-5, label, big value, hint). */
export function KpiCardSkeleton() {
  return (
    <div className="rounded-xl border border-border bg-card p-5">
      <Skeleton className="h-4 w-24" />
      <Skeleton className="mt-1.5 h-8 w-20" />
      <Skeleton className="mt-1 h-3 w-32" />
    </div>
  );
}

/** A row of KPI cards. Defaults to the admin overview grid; pass a
 *  grid class to match analytics (3-up) layouts. */
export function KpiRowSkeleton({
  count = 4,
  className,
}: {
  count?: number;
  className?: string;
}) {
  return (
    <div
      role="status"
      aria-label="Loading metrics"
      className={cn(
        "grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4",
        className,
      )}
    >
      <span className="sr-only">Loading metrics…</span>
      {Array.from({ length: count }, (_, i) => (
        <KpiCardSkeleton key={i} />
      ))}
    </div>
  );
}

/** The revenue chart card: title row, a 256px (h-64) chart area and
 *  the summary line beneath it. */
export function ChartBlockSkeleton() {
  return (
    <section
      role="status"
      aria-label="Loading chart"
      className="rounded-xl border border-border bg-card p-5"
    >
      <span className="sr-only">Loading chart…</span>
      <div className="mb-4 flex items-baseline justify-between">
        <Skeleton className="h-5 w-24" />
        <Skeleton className="h-4 w-48" />
      </div>
      <Skeleton className="h-64 w-full rounded-lg" />
      <Skeleton className="mt-3 h-4 w-64" />
    </section>
  );
}

/** Mirrors the admin overview: two KPI rows, the revenue chart,
 *  then the recent-orders table beside a side list. */
export function AdminOverviewSkeleton() {
  return (
    <div role="status" aria-label="Loading dashboard" className="flex flex-col gap-6">
      <span className="sr-only">Loading dashboard…</span>
      <KpiRowSkeleton count={4} />
      <KpiRowSkeleton count={4} />
      <ChartBlockSkeleton />
      <div className="grid grid-cols-1 gap-4 xl:grid-cols-3">
        <div className="xl:col-span-2">
          <TableSkeleton rows={5} cols={5} />
        </div>
        <div className="flex flex-col gap-3 rounded-xl border border-border bg-card p-5">
          <Skeleton className="h-5 w-32" />
          {Array.from({ length: 4 }, (_, i) => (
            <div key={i} className="flex items-center justify-between">
              <Skeleton className="h-4 w-28" />
              <Skeleton className="h-4 w-12" />
            </div>
          ))}
        </div>
      </div>
    </div>
  );
}

/** A generic admin list page: title/action row, filter row, table.
 *  Used by the admin segment loading state. */
export function AdminListSkeleton({ cols = 6 }: { cols?: number }) {
  return (
    <div role="status" aria-label="Loading" className="flex flex-col gap-6">
      <span className="sr-only">Loading…</span>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <Skeleton className="h-8 w-40" />
        <Skeleton className="h-10 w-32" />
      </div>
      <div className="flex flex-wrap gap-3">
        <Skeleton className="h-10 w-64" />
        <Skeleton className="h-10 w-36" />
      </div>
      <TableSkeleton rows={8} cols={cols} />
    </div>
  );
}

/** Mirrors the admin order/customer detail pages: back/title row,
 *  then a 3-column grid with a wide main column and a side rail. */
export function AdminDetailSkeleton() {
  return (
    <div role="status" aria-label="Loading details" className="flex flex-col gap-6">
      <span className="sr-only">Loading…</span>
      <div className="flex flex-wrap items-center gap-3">
        <Skeleton className="h-5 w-16" />
        <Skeleton className="h-8 w-56" />
        <Skeleton className="h-6 w-20 rounded-full" />
      </div>
      <div className="grid grid-cols-1 gap-4 xl:grid-cols-3">
        <div className="flex flex-col gap-4 xl:col-span-2">
          <section className="rounded-xl border border-border bg-card p-5">
            <Skeleton className="mb-4 h-5 w-28" />
            <div className="flex flex-col divide-y divide-border">
              {Array.from({ length: 3 }, (_, i) => (
                <div key={i} className="flex items-center gap-3 py-3">
                  <Skeleton className="h-10 w-10 rounded-lg" />
                  <div className="flex flex-1 flex-col gap-1.5">
                    <Skeleton className="h-4 w-1/2" />
                    <Skeleton className="h-3 w-24" />
                  </div>
                  <Skeleton className="h-4 w-16" />
                </div>
              ))}
            </div>
          </section>
          <section className="rounded-xl border border-border bg-card p-5">
            <Skeleton className="mb-4 h-5 w-24" />
            <div className="flex flex-col gap-2">
              {Array.from({ length: 3 }, (_, i) => (
                <div key={i} className="flex justify-between">
                  <Skeleton className="h-4 w-20" />
                  <Skeleton className="h-4 w-16" />
                </div>
              ))}
            </div>
          </section>
        </div>
        <section className="h-fit rounded-xl border border-border bg-card">
          <div className="border-b border-border px-5 py-3.5">
            <Skeleton className="h-5 w-24" />
          </div>
          <div className="flex flex-col gap-2 px-5 py-4">
            {Array.from({ length: 5 }, (_, i) => (
              <div key={i} className="flex justify-between gap-3">
                <Skeleton className="h-4 w-20" />
                <Skeleton className="h-4 w-28" />
              </div>
            ))}
          </div>
        </section>
      </div>
    </div>
  );
}

/** Mirrors the analytics page: KPI band, chart card, then a table
 *  card — a fair stand-in for any of the five report sections. */
export function AnalyticsSkeleton() {
  return (
    <div role="status" aria-label="Loading analytics" className="flex flex-col gap-6">
      <span className="sr-only">Loading analytics…</span>
      <div className="flex flex-wrap items-center gap-3">
        <Skeleton className="h-8 w-36" />
        <Skeleton className="ml-auto h-10 w-64" />
      </div>
      <KpiRowSkeleton
        count={6}
        className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3"
      />
      <ChartBlockSkeleton />
      <TableSkeleton rows={5} cols={6} />
    </div>
  );
}

/** Mirrors the review moderation queue: article cards (px-5 py-4)
 *  with a header line, body lines and an action row. */
export function ReviewListSkeleton({ rows = 3 }: { rows?: number }) {
  return (
    <div role="status" aria-label="Loading reviews" className="flex flex-col gap-4">
      <span className="sr-only">Loading reviews…</span>
      {Array.from({ length: rows }, (_, i) => (
        <article key={i} className="rounded-xl border border-border bg-card px-5 py-4">
          <div className="flex items-center justify-between gap-3">
            <Skeleton className="h-4 w-40" />
            <Skeleton className="h-4 w-24" />
          </div>
          <div className="mt-3 flex flex-col gap-2">
            <Skeleton className="h-4 w-full" />
            <Skeleton className="h-4 w-2/3" />
          </div>
          <div className="mt-4 flex gap-2">
            <Skeleton className="h-8 w-20" />
            <Skeleton className="h-8 w-20" />
          </div>
        </article>
      ))}
    </div>
  );
}

/**
 * A form stack that mirrors the real forms: an optional centered
 * heading block (auth pages), then `fields` label + input pairs
 * (label h-4, input h-10) and a submit button block. Width follows
 * the real form via className (auth forms are max-w-sm, the account
 * security form max-w-md, the admin product form max-w-3xl).
 */
export function FormSkeleton({
  fields = 2,
  heading = false,
  className,
}: {
  fields?: number;
  heading?: boolean;
  className?: string;
}) {
  return (
    <div
      role="status"
      aria-label="Loading form"
      className={cn("flex w-full flex-col gap-4", className)}
    >
      <span className="sr-only">Loading form…</span>
      {heading && (
        <div className="flex flex-col items-center gap-2 text-center">
          <Skeleton className="h-8 w-48" />
          <Skeleton className="h-4 w-64 max-w-full" />
        </div>
      )}
      {Array.from({ length: fields }, (_, i) => (
        <div key={i} className="flex flex-col gap-1">
          <Skeleton className="h-4 w-24" />
          <Skeleton className="h-10 w-full" />
        </div>
      ))}
      <Skeleton className="h-10 w-full" />
    </div>
  );
}
