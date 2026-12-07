import Link from "next/link";

import { formatUsd } from "@/lib/utils";
import type { BlogRelatedProduct } from "@/types/blog";

/**
 * Product recommendation cards inside/after an article — the
 * products are live catalog entries resolved by the backend from
 * the article's relatedProductIds, so prices are always current.
 */
export function ProductRail({ products }: { products: BlogRelatedProduct[] }) {
  if (products.length === 0) return null;
  return (
    <section aria-label="Related products" className="my-10">
      <h2 className="mb-4 text-xl font-semibold">Shop the guide</h2>
      <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3">
        {products.map((product) => (
          <Link
            key={product.id}
            href={`/products/${product.slug}`}
            className="group flex items-center gap-3 rounded-xl border border-border bg-card p-3 transition-shadow hover:shadow-md"
          >
            {product.image ? (
              // eslint-disable-next-line @next/next/no-img-element
              <img
                src={product.image}
                alt=""
                loading="lazy"
                className="h-16 w-16 shrink-0 rounded-lg object-cover"
              />
            ) : (
              <div className="flex h-16 w-16 shrink-0 items-center justify-center rounded-lg bg-muted font-bold text-muted-foreground">
                {product.name.charAt(0)}
              </div>
            )}
            <span className="min-w-0">
              <span className="block truncate text-sm font-medium group-hover:underline">
                {product.name}
              </span>
              <span className="block text-sm font-semibold">
                {formatUsd(product.price)}
              </span>
            </span>
          </Link>
        ))}
      </div>
    </section>
  );
}
