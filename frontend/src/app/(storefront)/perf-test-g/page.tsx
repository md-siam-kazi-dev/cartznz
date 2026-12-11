import type { Metadata } from "next";
import { cacheLife } from "next/cache";

import { Container } from "@/components/shared/container";
import { Reveal } from "@/components/shared/reveal";
import { ProductGrid } from "@/features/products/components/product-grid";
import { backendPublicGet } from "@/server/backend";
import type { Paginated } from "@/types/api";
import type { Product } from "@/types/product";

// TEMPORARY hydration bisect page — delete after diagnosis.
export const metadata: Metadata = {
  title: "Perf test G",
  robots: { index: false, follow: false },
};

async function getProducts() {
  "use cache";
  cacheLife("minutes");
  const result = await backendPublicGet<Paginated<Product>>(
    "/products?sort=newest&limit=8",
  );
  return result.items;
}

export default async function PerfTestG() {
  const products = await getProducts();
  return (
    <main className="flex flex-1 flex-col">
      <section className="border-b border-border">
        <Container className="flex flex-col items-start gap-6 py-20">
          <Reveal immediate>
            <h1 className="text-4xl font-bold">Perf test G</h1>
          </Reveal>
        </Container>
      </section>
      <section className="py-12">
        <Container>
          <Reveal>
            <h2 className="mb-6 text-2xl font-bold">Products</h2>
          </Reveal>
          <ProductGrid products={products} />
        </Container>
      </section>
    </main>
  );
}
