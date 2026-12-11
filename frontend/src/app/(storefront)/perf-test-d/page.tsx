import type { Metadata } from "next";

import { Container } from "@/components/shared/container";
import { Reveal } from "@/components/shared/reveal";
import { ProductGrid } from "@/features/products/components/product-grid";
import { productService } from "@/services/product.service";

// TEMPORARY hydration bisect page — delete after diagnosis.
export const metadata: Metadata = {
  title: "Perf test D",
  robots: { index: false, follow: false },
};

export default async function PerfTestD() {
  const result = await productService.list({ sort: "newest", limit: 8 });
  return (
    <main className="flex flex-1 flex-col">
      <section className="border-b border-border">
        <Container className="flex flex-col items-start gap-6 py-20">
          <Reveal immediate>
            <h1 className="text-4xl font-bold">Perf test D</h1>
          </Reveal>
        </Container>
      </section>
      <section className="py-12">
        <Container>
          <Reveal>
            <h2 className="mb-6 text-2xl font-bold">Products</h2>
          </Reveal>
          <ProductGrid products={result.items} />
        </Container>
      </section>
    </main>
  );
}
