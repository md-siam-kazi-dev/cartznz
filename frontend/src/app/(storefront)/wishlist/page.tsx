"use client";
import Image from "next/image";

import Link from "next/link";
import { Heart, ShoppingCart, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { Container } from "@/components/shared/container";
import { EmptyState } from "@/components/shared/empty-state";
import { PriceDisplay } from "@/components/shared/price-display";
import { WishlistGridSkeleton } from "@/components/skeletons/product-skeletons";
import { Button } from "@/components/ui/button";
import { useCurrentUser } from "@/hooks/use-current-user";
import { useWishlist } from "@/hooks/use-wishlist";
import { ApiError } from "@/lib/api-error";
import { wishlistService } from "@/services/wishlist.service";
import { isInStock } from "@/types/product";

export default function WishlistPage() {
  const { data: user, isLoading: userLoading } = useCurrentUser();
  const wishlist = useWishlist();

  async function moveToCart(productId: string, name: string, hasVariants: boolean) {
    if (hasVariants) {
      toast.info("Choose an option on the product page first");
      return;
    }
    try {
      await wishlistService.moveToCart(productId);
      wishlist.refresh();
      toast.success(`${name} moved to your cart`);
    } catch (err) {
      toast.error(err instanceof ApiError ? err.message : "Could not move that item");
    }
  }

  return (
    <Container as="main" className="py-10">
      <h1 className="mb-6 text-3xl font-semibold tracking-tight">Wishlist</h1>

      {userLoading || wishlist.isLoading ? (
        <WishlistGridSkeleton count={4} />
      ) : !user ? (
        <EmptyState
          title="Sign in to see your wishlist"
          description="Your saved products live on your account and follow you across devices."
          action={
            <Button asChild>
              <Link href="/login?next=/wishlist">Sign in</Link>
            </Button>
          }
        />
      ) : wishlist.items.length === 0 ? (
        <EmptyState
          title="Your wishlist is empty"
          description="Tap the heart on any product to save it here."
          action={
            <Button asChild>
              <Link href="/products">Browse products</Link>
            </Button>
          }
        />
      ) : (
        <div className="grid grid-cols-2 gap-4 md:grid-cols-3 xl:grid-cols-4">
          {wishlist.items.map((product) => {
            const primary =
              product.images.find((i) => i.is_primary) ?? product.images[0];
            const inStock = isInStock(product);
            return (
              <div
                key={product.id}
                className="flex flex-col overflow-hidden rounded-xl border border-border bg-card"
              >
                <Link href={`/products/${product.slug}`} className="relative block">
                  {primary ? (
                    <span className="relative block aspect-square w-full">
                      <Image
                        src={primary.url}
                        alt={primary.alt || product.name}
                        fill
                        sizes="(max-width: 767px) 50vw, 25vw"
                        className="object-cover"
                      />
                    </span>
                  ) : (
                    <div className="flex aspect-square w-full items-center justify-center bg-muted text-sm text-muted-foreground">
                      No image
                    </div>
                  )}
                </Link>
                <div className="flex flex-1 flex-col gap-2 p-4">
                  <Link
                    href={`/products/${product.slug}`}
                    className="font-medium leading-snug hover:underline"
                  >
                    {product.name}
                  </Link>
                  <PriceDisplay
                    cents={product.price}
                    compareAtCents={product.compare_at_price}
                  />
                  <span
                    className={
                      inStock
                        ? "text-xs font-medium text-success"
                        : "text-xs font-medium text-destructive"
                    }
                  >
                    {inStock ? "In stock" : "Out of stock"}
                  </span>
                  <div className="mt-auto flex gap-2 pt-2">
                    <Button
                      size="sm"
                      className="flex-1"
                      disabled={!inStock}
                      onClick={() =>
                        void moveToCart(product.id, product.name, product.has_variants)
                      }
                    >
                      <ShoppingCart /> Move to cart
                    </Button>
                    <Button
                      size="sm"
                      variant="outline"
                      aria-label={`Remove ${product.name} from wishlist`}
                      onClick={() => void wishlist.toggle(product.id, product.name)}
                    >
                      <Trash2 className="h-4 w-4" />
                    </Button>
                  </div>
                </div>
              </div>
            );
          })}
        </div>
      )}

      <p className="mt-6 flex items-center gap-2 text-sm text-muted-foreground">
        <Heart className="h-4 w-4" /> Saved items never reserve stock — availability
        is checked again at checkout.
      </p>
    </Container>
  );
}
