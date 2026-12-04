import { Container } from "@/components/shared/container";
import { ConfirmationSkeleton } from "@/components/skeletons/commerce-skeletons";

/** Confirmation loading state: mirrors the centered confirmation. */
export default function ConfirmationLoading() {
  return (
    <Container className="py-16">
      <ConfirmationSkeleton />
    </Container>
  );
}
