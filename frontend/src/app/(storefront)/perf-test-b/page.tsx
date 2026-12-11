import { Suspense } from "react";
import type { Metadata } from "next";

import { Container } from "@/components/shared/container";
import { Reveal } from "@/components/shared/reveal";
import { ProductGrid } from "@/features/products/components/product-grid";
import { productService } from "@/services/product.service";

// TEMPORARY hydration bisect page — delete after diagnosis.
export const metadata: Metadata = {
  title: "Perf test B",
  robots: { index: false, follow: false },
};

async function StreamedProducts() {
  const result = await productService.list({ sort: "newest", limit: 8 });
  return <ProductGrid products={result.items} />;
}

export default function PerfTestB() {
  return (
    <main className="flex flex-1 flex-col">
      <section className="border-b border-border">
        <Container className="flex flex-col items-start gap-6 py-20">
          <Reveal immediate>
            <h1 className="text-4xl font-bold">Perf test B</h1>
          </Reveal>
        </Container>
      </section>
      <section className="py-12">
        <Container>
          <Reveal>
            <h2 className="mb-6 text-2xl font-bold">Products</h2>
          </Reveal>
          <Suspense fallback={<div className="h-96 animate-pulse bg-muted" />}>
            <StreamedProducts />
          </Suspense>
        </Container>
      </section>
    </main>
  );
}
