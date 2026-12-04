import { Container } from "@/components/shared/container";
import { Skeleton } from "@/components/ui/skeleton";

/**
 * Storefront catalog skeletons. Each one mirrors the geometry of the
 * real component it stands in for — same grid columns, same card
 * aspect ratio, same paddings — so the page does not shift when the
 * data arrives. Built only from the shared Skeleton primitive.
 */

export function ProductCardSkeleton() {
  return (
    <div className="flex flex-col overflow-hidden rounded-xl border border-border bg-card">
      {/* Product image — aspect-square, like ProductCard */}
      <Skeleton className="aspect-square w-full rounded-none" />
      <div className="flex flex-1 flex-col gap-2 p-4">
        <Skeleton className="h-5 w-3/4" />
        <Skeleton className="h-4 w-24" />
        <Skeleton className="h-5 w-20" />
        <Skeleton className="h-3 w-14" />
        <div className="mt-auto pt-2">
          <Skeleton className="h-9 w-full" />
        </div>
      </div>
    </div>
  );
}

export function ProductGridSkeleton({ count = 8 }: { count?: number }) {
  return (
    <div
      role="status"
      aria-label="Loading products"
      className="grid grid-cols-2 gap-3 sm:gap-4 md:grid-cols-3 xl:grid-cols-4"
    >
      <span className="sr-only">Loading products…</span>
      {Array.from({ length: count }, (_, i) => (
        <ProductCardSkeleton key={i} />
      ))}
    </div>
  );
}

/** Wishlist cards match the product grid but have no rating row and
 *  carry a two-button footer (Move to cart + remove). */
export function WishlistGridSkeleton({ count = 4 }: { count?: number }) {
  return (
    <div
      role="status"
      aria-label="Loading wishlist"
      className="grid grid-cols-2 gap-3 sm:gap-4 md:grid-cols-3 xl:grid-cols-4"
    >
      <span className="sr-only">Loading wishlist…</span>
      {Array.from({ length: count }, (_, i) => (
        <div
          key={i}
          className="flex flex-col overflow-hidden rounded-xl border border-border bg-card"
        >
          <Skeleton className="aspect-square w-full rounded-none" />
          <div className="flex flex-1 flex-col gap-2 p-4">
            <Skeleton className="h-5 w-3/4" />
            <Skeleton className="h-5 w-20" />
            <Skeleton className="h-3 w-14" />
            <div className="mt-auto flex gap-2 pt-2">
              <Skeleton className="h-9 flex-1" />
              <Skeleton className="h-9 w-9" />
            </div>
          </div>
        </div>
      ))}
    </div>
  );
}

/** Mirrors ProductDetail (gallery left, buy panel right) plus the
 *  breadcrumb above it and the description block below it. */
export function ProductDetailSkeleton() {
  return (
    <div role="status" aria-label="Loading product">
      <span className="sr-only">Loading product…</span>
      <Skeleton className="mb-6 h-4 w-56" />
      <div className="grid gap-8 lg:grid-cols-2 lg:gap-10">
        <div className="flex flex-col gap-3">
          <Skeleton className="aspect-square w-full rounded-xl" />
          <div className="flex gap-2">
            {Array.from({ length: 4 }, (_, i) => (
              <Skeleton key={i} className="h-16 w-16 rounded-lg" />
            ))}
          </div>
        </div>
        <div className="flex flex-col gap-4">
          <Skeleton className="h-9 w-3/4" />
          <Skeleton className="h-8 w-40" />
          <Skeleton className="h-4 w-32" />
          <div className="flex flex-col gap-2">
            <Skeleton className="h-4 w-full" />
            <Skeleton className="h-4 w-2/3" />
          </div>
          <div className="flex flex-wrap gap-2">
            {Array.from({ length: 3 }, (_, i) => (
              <Skeleton key={i} className="h-9 w-16" />
            ))}
          </div>
          <Skeleton className="h-4 w-24" />
          <div className="flex items-center gap-3">
            <Skeleton className="h-10 w-20" />
            <Skeleton className="h-10 flex-1" />
            <Skeleton className="h-10 w-10" />
          </div>
        </div>
      </div>
      <section className="mt-12 max-w-3xl">
        <Skeleton className="mb-3 h-6 w-32" />
        <div className="flex flex-col gap-2">
          <Skeleton className="h-4 w-full" />
          <Skeleton className="h-4 w-full" />
          <Skeleton className="h-4 w-1/2" />
        </div>
      </section>
    </div>
  );
}

function SectionHeaderSkeleton() {
  return (
    <div className="mb-6 flex items-end justify-between">
      <Skeleton className="h-8 w-52" />
      <Skeleton className="h-4 w-16" />
    </div>
  );
}

/** Mirrors the home page catalog sections: category showcase grid,
 *  then two product sections (featured / new arrivals). */
export function HomeCatalogSkeleton() {
  return (
    <div role="status" aria-label="Loading catalog">
      <span className="sr-only">Loading the catalog…</span>
      <section className="py-10">
        <Container>
          <Skeleton className="mb-6 h-8 w-56" />
          <div className="grid grid-cols-2 gap-3 sm:gap-4 md:grid-cols-3 xl:grid-cols-4">
            {Array.from({ length: 4 }, (_, i) => (
              <div
                key={i}
                className="flex flex-col gap-2 rounded-xl border border-border bg-card p-5"
              >
                <Skeleton className="h-5 w-1/2" />
                <Skeleton className="h-4 w-3/4" />
              </div>
            ))}
          </div>
        </Container>
      </section>
      <section className="py-10">
        <Container>
          <SectionHeaderSkeleton />
          <ProductGridSkeleton count={4} />
        </Container>
      </section>
      <section className="py-10">
        <Container>
          <SectionHeaderSkeleton />
          <ProductGridSkeleton count={4} />
        </Container>
      </section>
    </div>
  );
}

/** Mirrors the product reviews section: rating summary (big average
 *  + distribution bars) followed by divided review rows. */
export function ReviewsSkeleton({ rows = 2 }: { rows?: number }) {
  return (
    <div role="status" aria-label="Loading reviews">
      <span className="sr-only">Loading reviews…</span>
      <div className="flex flex-col gap-6 sm:flex-row sm:gap-10">
        <div className="flex flex-col gap-1.5">
          <Skeleton className="h-9 w-24" />
          <Skeleton className="h-4 w-20" />
        </div>
        <div className="flex w-full max-w-xs flex-col gap-1.5">
          {Array.from({ length: 5 }, (_, i) => (
            <Skeleton key={i} className="h-3 w-full" />
          ))}
        </div>
      </div>
      <div className="mt-4">
        {Array.from({ length: rows }, (_, i) => (
          <article key={i} className="border-b border-border py-5 last:border-0">
            <div className="flex flex-wrap items-center gap-2">
              <Skeleton className="h-4 w-24" />
              <Skeleton className="h-4 w-28" />
              <Skeleton className="ml-auto h-3 w-16" />
            </div>
            <Skeleton className="mt-2 h-5 w-48" />
            <div className="mt-1 flex flex-col gap-1.5">
              <Skeleton className="h-4 w-full" />
              <Skeleton className="h-4 w-2/3" />
            </div>
          </article>
        ))}
      </div>
    </div>
  );
}

/** Mirrors the /products listing: breadcrumb, title, count line,
 *  the w-64 filter rail (desktop) and the product grid. */
export function ProductsListingSkeleton() {
  return (
    <div role="status" aria-label="Loading products">
      <span className="sr-only">Loading products…</span>
      <Skeleton className="mb-2 h-4 w-40" />
      <Skeleton className="mb-2 h-9 w-64" />
      <Skeleton className="mb-6 h-4 w-24" />
      <div className="flex flex-col lg:flex-row lg:gap-8">
        <div className="hidden w-64 shrink-0 flex-col gap-5 lg:flex">
          {Array.from({ length: 4 }, (_, i) => (
            <div key={i} className="flex flex-col gap-2">
              <Skeleton className="h-4 w-20" />
              <Skeleton className="h-10 w-full" />
            </div>
          ))}
          <Skeleton className="h-10 w-full" />
        </div>
        <div className="min-w-0 flex-1">
          <ProductGridSkeleton count={8} />
        </div>
      </div>
    </div>
  );
}
