import Link from "next/link";

import { PriceDisplay } from "@/components/shared/price-display";
import type { Product } from "@/types/product";

export function ProductCard({ product }: { product: Product }) {
  const primary = product.images.find((img) => img.is_primary) ?? product.images[0];
  return (
    <Link
      href={`/products/${product.slug}`}
      className="group flex flex-col overflow-hidden rounded-xl border border-border bg-card"
    >
      {primary && (
        // Plain img: product image hosts are configured in Phase 3.
        // eslint-disable-next-line @next/next/no-img-element
        <img
          src={primary.url}
          alt={primary.alt}
          className="aspect-square w-full object-cover"
          loading="lazy"
        />
      )}
      <div className="flex flex-1 flex-col gap-2 p-4">
        <span className="font-medium leading-snug">{product.name}</span>
        <PriceDisplay cents={product.price} compareAtCents={product.sale_price} />
      </div>
    </Link>
  );
}
