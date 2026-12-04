import { Skeleton } from "@/components/ui/skeleton";

/**
 * Cart, checkout and customer-account skeletons. Each mirrors the
 * real layout it replaces — same grids, row heights and paddings —
 * and is built only from the shared Skeleton primitive.
 */

function SummaryCardSkeleton({ lines = 3 }: { lines?: number }) {
  return (
    <aside className="flex h-fit flex-col gap-4 rounded-xl border border-border p-5">
      <Skeleton className="h-6 w-32" />
      <div className="flex flex-col gap-2">
        {Array.from({ length: lines }, (_, i) => (
          <div key={i} className="flex justify-between">
            <Skeleton className="h-4 w-20" />
            <Skeleton className="h-4 w-14" />
          </div>
        ))}
      </div>
      <div className="flex justify-between border-t border-border pt-3">
        <Skeleton className="h-5 w-14" />
        <Skeleton className="h-5 w-16" />
      </div>
      <Skeleton className="h-11 w-full" />
    </aside>
  );
}

/** Mirrors the cart page: line-item list (80px thumbs, qty stepper,
 *  line total) beside the 360px order-summary card. */
export function CartSkeleton({ items = 3 }: { items?: number }) {
  return (
    <div
      role="status"
      aria-label="Loading cart"
      className="grid gap-8 lg:grid-cols-[1fr_360px]"
    >
      <span className="sr-only">Loading cart…</span>
      <div className="flex flex-col divide-y divide-border rounded-xl border border-border">
        {Array.from({ length: items }, (_, i) => (
          <div key={i} className="flex gap-4 p-4">
            <Skeleton className="h-20 w-20 shrink-0 rounded-lg" />
            <div className="flex flex-1 flex-col gap-1">
              <Skeleton className="h-5 w-1/2" />
              <Skeleton className="h-4 w-24" />
              <div className="mt-auto flex items-center justify-between pt-2">
                <Skeleton className="h-8 w-28" />
                <Skeleton className="h-5 w-16" />
              </div>
            </div>
          </div>
        ))}
      </div>
      <SummaryCardSkeleton />
    </div>
  );
}

/** The saved-address radio options inside the checkout form. */
export function AddressOptionsSkeleton({ count = 2 }: { count?: number }) {
  return (
    <div role="status" aria-label="Loading addresses" className="flex flex-col gap-3">
      <span className="sr-only">Loading addresses…</span>
      {Array.from({ length: count }, (_, i) => (
        <div key={i} className="flex items-start gap-3 rounded-lg border border-border p-3">
          <Skeleton className="mt-1 h-4 w-4 rounded-full" />
          <div className="flex flex-1 flex-col gap-1.5">
            <Skeleton className="h-4 w-1/3" />
            <Skeleton className="h-4 w-2/3" />
          </div>
        </div>
      ))}
    </div>
  );
}

/** Mirrors the checkout page: stacked address/payment sections in
 *  the main column, 380px order-summary card on the right. */
export function CheckoutSkeleton() {
  return (
    <div
      role="status"
      aria-label="Loading checkout"
      className="grid gap-8 lg:grid-cols-[1fr_380px]"
    >
      <span className="sr-only">Loading checkout…</span>
      <div className="flex flex-col gap-6">
        <section className="rounded-xl border border-border p-5">
          <Skeleton className="mb-4 h-6 w-40" />
          <AddressOptionsSkeleton />
        </section>
        <section className="rounded-xl border border-border p-5">
          <Skeleton className="mb-1 h-6 w-24" />
          <Skeleton className="mb-4 h-4 w-64" />
          <Skeleton className="h-10 w-full" />
        </section>
      </div>
      <SummaryCardSkeleton lines={4} />
    </div>
  );
}

/** Mirrors the checkout confirmation: centered icon, heading,
 *  order line and two buttons in a max-w-lg column. */
export function ConfirmationSkeleton() {
  return (
    <div
      role="status"
      aria-label="Loading order"
      className="mx-auto flex max-w-lg flex-col items-center gap-4 text-center"
    >
      <span className="sr-only">Loading your order…</span>
      <Skeleton className="h-14 w-14 rounded-full" />
      <Skeleton className="h-9 w-72 max-w-full" />
      <Skeleton className="h-4 w-48" />
      <Skeleton className="h-4 w-full" />
      <Skeleton className="h-4 w-2/3" />
      <div className="flex gap-2">
        <Skeleton className="h-10 w-28" />
        <Skeleton className="h-10 w-36" />
      </div>
    </div>
  );
}

/** The divided order rows used by the account orders list and the
 *  account overview's recent-orders list. */
export function OrderRowsSkeleton({ rows = 4 }: { rows?: number }) {
  return (
    <div
      role="status"
      aria-label="Loading orders"
      className="flex flex-col divide-y divide-border rounded-xl border border-border"
    >
      <span className="sr-only">Loading orders…</span>
      {Array.from({ length: rows }, (_, i) => (
        <div key={i} className="flex items-center justify-between gap-3 p-4">
          <span className="flex flex-col gap-1.5">
            <Skeleton className="h-5 w-32" />
            <Skeleton className="h-4 w-24" />
          </span>
          <span className="flex flex-col items-end gap-1.5">
            <Skeleton className="h-5 w-16" />
            <Skeleton className="h-4 w-20" />
          </span>
        </div>
      ))}
    </div>
  );
}

/** Mirrors the account overview: greeting, three stat cards, then
 *  the recent-orders list. */
export function AccountOverviewSkeleton() {
  return (
    <div role="status" aria-label="Loading account" className="flex flex-col gap-6">
      <span className="sr-only">Loading account…</span>
      <div className="flex flex-col gap-1.5">
        <Skeleton className="h-8 w-56" />
        <Skeleton className="h-4 w-40" />
      </div>
      <div className="grid gap-4 sm:grid-cols-3">
        {Array.from({ length: 3 }, (_, i) => (
          <div key={i} className="flex flex-col gap-2 rounded-xl border border-border p-4">
            <Skeleton className="h-4 w-24" />
            <Skeleton className="h-8 w-16" />
          </div>
        ))}
      </div>
      <div>
        <Skeleton className="mb-3 h-6 w-36" />
        <OrderRowsSkeleton rows={3} />
      </div>
    </div>
  );
}

/** Mirrors the account addresses grid: two-column cards with a
 *  label row, address lines and an action row. */
export function AddressGridSkeleton({ count = 2 }: { count?: number }) {
  return (
    <div
      role="status"
      aria-label="Loading addresses"
      className="grid gap-4 sm:grid-cols-2"
    >
      <span className="sr-only">Loading addresses…</span>
      {Array.from({ length: count }, (_, i) => (
        <div key={i} className="flex flex-col gap-2 rounded-xl border border-border p-4">
          <Skeleton className="h-5 w-24" />
          <Skeleton className="h-4 w-full" />
          <Skeleton className="h-4 w-2/3" />
          <div className="mt-auto flex gap-2 pt-2">
            <Skeleton className="h-8 w-16" />
            <Skeleton className="h-8 w-16" />
          </div>
        </div>
      ))}
    </div>
  );
}

/** Mirrors the account order detail: header block, items card +
 *  tracking on the left, pricing/address cards in a 320px rail. */
export function OrderDetailSkeleton() {
  return (
    <div role="status" aria-label="Loading order" className="flex flex-col gap-6">
      <span className="sr-only">Loading order…</span>
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div className="flex flex-col gap-1.5">
          <Skeleton className="h-8 w-52" />
          <Skeleton className="h-4 w-36" />
        </div>
        <div className="flex flex-col items-end gap-1.5">
          <Skeleton className="h-4 w-24" />
          <Skeleton className="h-4 w-20" />
        </div>
      </div>
      <div className="grid gap-6 lg:grid-cols-[1fr_320px]">
        <div className="flex flex-col gap-6">
          <section className="rounded-xl border border-border">
            <div className="border-b border-border p-4">
              <Skeleton className="h-5 w-16" />
            </div>
            <div className="flex flex-col divide-y divide-border">
              {Array.from({ length: 2 }, (_, i) => (
                <div key={i} className="flex gap-4 p-4">
                  <Skeleton className="h-16 w-16 shrink-0 rounded-lg" />
                  <div className="flex flex-1 flex-col gap-1.5">
                    <Skeleton className="h-5 w-1/2" />
                    <Skeleton className="h-4 w-24" />
                    <Skeleton className="h-4 w-16" />
                  </div>
                  <Skeleton className="h-5 w-16" />
                </div>
              ))}
            </div>
          </section>
          <section className="rounded-xl border border-border p-4">
            <Skeleton className="mb-3 h-5 w-32" />
            <div className="flex flex-col gap-3">
              {Array.from({ length: 3 }, (_, i) => (
                <div key={i} className="flex gap-3">
                  <Skeleton className="mt-1.5 h-2.5 w-2.5 shrink-0 rounded-full" />
                  <div className="flex flex-col gap-1">
                    <Skeleton className="h-4 w-28" />
                    <Skeleton className="h-3 w-20" />
                  </div>
                </div>
              ))}
            </div>
          </section>
        </div>
        <div className="flex flex-col gap-6">
          <section className="h-fit rounded-xl border border-border p-4">
            <Skeleton className="mb-3 h-5 w-16" />
            <div className="flex flex-col gap-2">
              {Array.from({ length: 4 }, (_, i) => (
                <div key={i} className="flex justify-between">
                  <Skeleton className="h-4 w-20" />
                  <Skeleton className="h-4 w-14" />
                </div>
              ))}
            </div>
          </section>
        </div>
      </div>
    </div>
  );
}
