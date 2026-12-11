"use client";

import { useMemo, useState } from "react";
import Image from "next/image";
import { Heart, ShoppingCart } from "lucide-react";
import { toast } from "sonner";

import { PriceDisplay } from "@/components/shared/price-display";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";
import { useCart } from "@/hooks/use-cart";
import { useWishlist } from "@/hooks/use-wishlist";
import {
  availableQuantity,
  discountPercent,
  isInStock,
  isLowStock,
  type Product,
  type ProductVariant,
} from "@/types/product";

import { RatingStars } from "./rating-stars";

export function ProductDetail({ product }: { product: Product }) {
  const { add } = useCart();
  const wishlist = useWishlist();
  const wished = wishlist.isWished(product.id);
  const images = useMemo(
    () => [...product.images].sort((a, b) => a.sort_order - b.sort_order),
    [product.images],
  );
  const [selectedImage, setSelectedImage] = useState(0);
  const [variant, setVariant] = useState<ProductVariant | null>(null);
  const [quantity, setQuantity] = useState(1);

  const activePrice = variant ? variant.price : product.price;
  const activeCompare = variant
    ? variant.compare_at_price
    : product.compare_at_price;
  const discount = discountPercent(activePrice, activeCompare);
  const needsVariant = product.has_variants;
  const inStock = needsVariant
    ? variant
      ? isInStock(product, variant)
      : product.variants.some((v) => v.is_active && isInStock(product, v))
    : isInStock(product);
  const lowStock = variant
    ? isInStock(product, variant) && isLowStock(product, variant)
    : isLowStock(product);
  const maxQty = variant
    ? availableQuantity(product, variant)
    : availableQuantity(product);
  const canAdd =
    inStock &&
    (!needsVariant || variant !== null) &&
    quantity >= 1 &&
    quantity <= maxQty;

  function onAddToCart() {
    if (needsVariant && !variant) {
      toast.error("Please choose an option first");
      return;
    }
    const primary = images.find((i) => i.is_primary) ?? images[0];
    void add(
      {
        productId: product.id,
        variantId: variant?.id ?? null,
        name: variant ? `${product.name} — ${variant.name}` : product.name,
        image: primary?.url ?? null,
        unitPriceCents: activePrice,
      },
      quantity,
    );
  }

  const main = images[selectedImage];

  return (
    <div className="grid gap-8 lg:grid-cols-2 lg:gap-10">
      {/* Gallery */}
      <div className="flex flex-col gap-3">
        {main ? (
          <span className="relative block aspect-square w-full overflow-hidden rounded-xl border border-border">
            <Image
              src={main.url}
              alt={main.alt || product.name}
              fill
              priority
              sizes="(max-width: 1023px) 100vw, 50vw"
              className="object-cover"
            />
          </span>
        ) : (
          <div className="flex aspect-square w-full items-center justify-center rounded-xl border border-border bg-muted text-muted-foreground">
            No image
          </div>
        )}
        {images.length > 1 && (
          <div className="flex flex-wrap gap-2">
            {images.map((image, i) => (
              <button
                key={`${image.url}-${i}`}
                type="button"
                onClick={() => setSelectedImage(i)}
                aria-label={`View image ${i + 1}`}
                className={cn(
                  "overflow-hidden rounded-lg border-2",
                  i === selectedImage
                    ? "border-primary"
                    : "border-transparent opacity-70 hover:opacity-100",
                )}
              >
                <Image
                  src={image.url}
                  alt={image.alt || product.name}
                  width={64}
                  height={64}
                  className="h-16 w-16 object-cover"
                />
              </button>
            ))}
          </div>
        )}
      </div>

      {/* Information */}
      <div className="flex flex-col gap-4">
        <h1 className="text-2xl font-semibold tracking-tight sm:text-3xl">{product.name}</h1>
        <RatingStars average={product.rating.average} count={product.rating.count} />
        <div className="flex flex-wrap items-baseline gap-3">
          <PriceDisplay
            cents={activePrice}
            compareAtCents={activeCompare}
            className="text-2xl"
          />
          {discount != null && (
            <span className="rounded-full bg-destructive px-2 py-0.5 text-xs font-semibold text-destructive-foreground">
              Save {discount}%
            </span>
          )}
        </div>
        <p className="text-sm text-muted-foreground">SKU: {variant ? variant.sku : product.sku}</p>
        {product.short_description && (
          <p className="text-muted-foreground">{product.short_description}</p>
        )}

        {needsVariant && (
          <fieldset className="flex flex-col gap-2">
            <legend className="text-sm font-medium">
              Choose an option{variant ? `: ${variant.name}` : ""}
            </legend>
            <div className="flex flex-wrap gap-2">
              {product.variants
                .filter((v) => v.is_active)
                .map((v) => {
                  const vStock = isInStock(product, v);
                  return (
                    <button
                      key={v.id}
                      type="button"
                      disabled={!vStock}
                      onClick={() => {
                        setVariant(v);
                        setQuantity(1);
                      }}
                      className={cn(
                        "rounded-md border px-3 py-2 text-sm",
                        variant?.id === v.id
                          ? "border-primary bg-primary text-primary-foreground"
                          : "border-input bg-background hover:bg-accent",
                        !vStock && "cursor-not-allowed opacity-50",
                      )}
                    >
                      {v.name}
                      {!vStock && " (out of stock)"}
                    </button>
                  );
                })}
            </div>
          </fieldset>
        )}

        <p
          className={
            !inStock
              ? "text-sm font-medium text-destructive"
              : lowStock
                ? "text-sm font-medium text-warning"
                : "text-sm font-medium text-success"
          }
        >
          {!inStock
            ? "Out of stock"
            : lowStock
              ? "Low stock — order soon"
              : "In stock"}
          {inStock && Number.isFinite(maxQty) && maxQty > 0 && (
            <span className="text-muted-foreground"> · {maxQty} available</span>
          )}
        </p>

        {/* Buy row: on mobile the quantity + Add to cart share one
            line (Add stretches) and Save drops to its own full-width
            line — the old single row was ~430px wide and crushed
            itself on a 360px phone. From sm up it is one row again. */}
        <div className="flex flex-col gap-3 sm:flex-row sm:items-center">
          <div className="flex items-center gap-3">
            <label className="flex shrink-0 items-center gap-2 text-sm">
              Quantity
              <input
                type="number"
                min={1}
                max={Number.isFinite(maxQty) ? maxQty : undefined}
                value={quantity}
                onChange={(e) =>
                  setQuantity(Math.max(1, Math.trunc(Number(e.target.value) || 1)))
                }
                className="h-10 w-20 rounded-md border border-input bg-background px-3 text-sm"
              />
            </label>
            <Button
              size="lg"
              className="flex-1 whitespace-nowrap sm:flex-none"
              disabled={!canAdd}
              onClick={onAddToCart}
            >
              <ShoppingCart /> Add to cart
            </Button>
          </div>
          <Button
            size="lg"
            variant="outline"
            className="w-full sm:w-auto"
            onClick={() => void wishlist.toggle(product.id, product.name)}
            aria-label={wished ? "Remove from wishlist" : "Add to wishlist"}
          >
            <Heart className={cn(wished && "fill-destructive text-destructive")} />
            {wished ? "Saved" : "Save"}
          </Button>
        </div>
        {needsVariant && !variant && (
          <p className="text-xs text-muted-foreground">
            Select an option above before adding to cart.
          </p>
        )}
        <p className="text-xs text-muted-foreground">
          Prices in USD. Shipping and delivery estimates are calculated at
          checkout.
        </p>
      </div>
    </div>
  );
}
