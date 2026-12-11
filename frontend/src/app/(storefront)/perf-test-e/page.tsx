import { Suspense } from "react";
import type { Metadata } from "next";

import { Container } from "@/components/shared/container";
import { ProductCard } from "@/features/products/components/product-card";
import { productService } from "@/services/product.service";

// TEMPORARY hydration bisect page — delete after diagnosis.
export const metadata: Metadata = {
  title: "Perf test E",
  robots: { index: false, follow: false },
};

async function StreamedProducts() {
  const result = await productService.list({ sort: "newest", limit: 8 });
  return (
    <div className="grid grid-cols-2 gap-3 sm:gap-4 md:grid-cols-3 xl:grid-cols-4">
      {result.items.map((product) => (
        <ProductCard key={product.id} product={product} />
      ))}
    </div>
  );
}

export default function PerfTestE() {
  return (
    <main className="flex flex-1 flex-col">
      <section className="py-12">
        <Container>
          <h1 className="mb-6 text-4xl font-bold">Perf test E</h1>
          <Suspense fallback={<div className="h-96 animate-pulse bg-muted" />}>
            <StreamedProducts />
          </Suspense>
        </Container>
      </section>
    </main>
  );
}
