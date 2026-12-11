"use client";

import Link from "next/link";
import { Heart, ShoppingCart } from "lucide-react";

import { PriceDisplay } from "@/components/shared/price-display";
import { Button } from "@/components/ui/button";
import { useCart } from "@/hooks/use-cart";
import { useWishlist } from "@/hooks/use-wishlist";
import { cn } from "@/lib/utils";
import {
  discountPercent,
  isInStock,
  isLowStock,
  type Product,
} from "@/types/product";

import { RatingStars } from "./rating-stars";

export function ProductCard({ product }: { product: Product }) {
  const { add } = useCart();
  const wishlist = useWishlist();
  const wished = wishlist.isWished(product.id);
  const primary =
    product.images.find((img) => img.is_primary) ?? product.images[0];
  const discount = discountPercent(product.price, product.compare_at_price);
  const inStock = isInStock(product);
  const lowStock = inStock && isLowStock(product);
  // Variant products must pick a variant on the detail page first.
  const needsVariant = product.has_variants;

  function onAddToCart() {
    void add({
      productId: product.id,
      variantId: null,
      name: product.name,
      image: primary?.url ?? null,
      unitPriceCents: product.price,
    });
  }

  return (
    <div className="group flex h-full flex-col overflow-hidden rounded-xl border border-border bg-card">
      {/* The wishlist button sits outside the image link: a <button>
          inside an <a> is invalid HTML and breaks hydration. */}
      <div className="relative">
        <Link href={`/products/${product.slug}`} className="block">
          {primary ? (
            // Plain img: image hosts come from the catalog data (storage
            // provider URLs), so next/image remote patterns don't apply.
            // eslint-disable-next-line @next/next/no-img-element
            <img
              src={primary.url}
              alt={primary.alt}
              className="aspect-square w-full object-cover"
              loading="lazy"
            />
          ) : (
            <div className="flex aspect-square w-full items-center justify-center bg-muted text-sm text-muted-foreground">
              No image
            </div>
          )}
          {discount != null && (
            <span className="absolute left-2 top-2 rounded-full bg-destructive px-2 py-0.5 text-xs font-semibold text-destructive-foreground">
              -{discount}%
            </span>
          )}
        </Link>
        <button
          type="button"
          onClick={() => void wishlist.toggle(product.id, product.name)}
          aria-label={wished ? "Remove from wishlist" : "Add to wishlist"}
          className="absolute right-2 top-2 flex h-8 w-8 items-center justify-center rounded-full bg-background/90 shadow-sm transition hover:bg-background"
        >
          <Heart
            className={cn("h-4 w-4", wished && "fill-destructive text-destructive")}
          />
        </button>
      </div>
      <div className="flex flex-1 flex-col gap-1.5 p-3 sm:gap-2 sm:p-4">
        <Link
          href={`/products/${product.slug}`}
          className="line-clamp-2 min-h-10 font-medium leading-snug hover:underline"
        >
          {product.name}
        </Link>
        <RatingStars average={product.rating.average} count={product.rating.count} />
        <PriceDisplay
          cents={product.price}
          compareAtCents={product.compare_at_price}
        />
        <span
          className={
            !inStock
              ? "text-xs font-medium text-destructive"
              : lowStock
                ? "text-xs font-medium text-warning"
                : "text-xs font-medium text-success"
          }
        >
          {!inStock ? "Out of stock" : lowStock ? "Low stock" : "In stock"}
        </span>
        <div className="mt-auto pt-2">
          {needsVariant ? (
            <Button asChild variant="outline" size="sm" className="w-full whitespace-nowrap">
              <Link href={`/products/${product.slug}`}>Choose options</Link>
            </Button>
          ) : (
            <Button
              size="sm"
              className="w-full whitespace-nowrap"
              disabled={!inStock}
              onClick={onAddToCart}
            >
              <ShoppingCart /> Add to cart
            </Button>
          )}
        </div>
      </div>
    </div>
  );
}
