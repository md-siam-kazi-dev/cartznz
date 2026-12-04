import { Container } from "@/components/shared/container";
import { ProductDetailSkeleton } from "@/components/skeletons/product-skeletons";
import { Footer } from "@/components/storefront/footer";
import { Header } from "@/components/storefront/header";

/** Product detail loading state: mirrors the detail page container. */
export default function ProductDetailLoading() {
  return (
    <>
      <Header />
      <main className="flex flex-1 flex-col">
        <Container className="py-8">
          <ProductDetailSkeleton />
        </Container>
      </main>
      <Footer />
    </>
  );
}
