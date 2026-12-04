import { Container } from "@/components/shared/container";
import { WishlistGridSkeleton } from "@/components/skeletons/product-skeletons";
import { Skeleton } from "@/components/ui/skeleton";

/** Wishlist loading state: mirrors the wishlist page grid. */
export default function WishlistLoading() {
  return (
    <Container className="py-10">
      <Skeleton className="mb-6 h-9 w-36" />
      <WishlistGridSkeleton count={4} />
    </Container>
  );
}
