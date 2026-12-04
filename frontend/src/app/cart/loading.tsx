import { Container } from "@/components/shared/container";
import { CartSkeleton } from "@/components/skeletons/commerce-skeletons";
import { Skeleton } from "@/components/ui/skeleton";

/** Cart loading state: mirrors the cart page (title + list/summary). */
export default function CartLoading() {
  return (
    <Container className="py-10">
      <Skeleton className="mb-6 h-9 w-48" />
      <CartSkeleton />
    </Container>
  );
}
