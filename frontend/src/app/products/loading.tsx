import { Container } from "@/components/shared/container";
import { ProductsListingSkeleton } from "@/components/skeletons/product-skeletons";
import { Footer } from "@/components/storefront/footer";
import { Header } from "@/components/storefront/header";

/** /products loading state: mirrors the listing page container. */
export default function ProductsLoading() {
  return (
    <>
      <Header />
      <main className="flex flex-1 flex-col">
        <Container className="py-8">
          <ProductsListingSkeleton />
        </Container>
      </main>
      <Footer />
    </>
  );
}
