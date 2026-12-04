import { Container } from "@/components/shared/container";
import { CheckoutSkeleton } from "@/components/skeletons/commerce-skeletons";
import { Skeleton } from "@/components/ui/skeleton";

/** Checkout loading state: mirrors the checkout page grid. */
export default function CheckoutLoading() {
  return (
    <Container className="py-10">
      <Skeleton className="mb-6 h-9 w-44" />
      <CheckoutSkeleton />
    </Container>
  );
}
