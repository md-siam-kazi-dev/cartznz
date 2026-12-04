import { Container } from "@/components/shared/container";
import { ProductDetailSkeleton } from "@/components/skeletons/product-skeletons";

/** Product detail loading state: mirrors the detail page container. */
export default function ProductDetailLoading() {
  return (
    <>
      <main className="flex flex-1 flex-col">
        <Container className="py-8">
          <ProductDetailSkeleton />
        </Container>
      </main>
    </>
  );
}
