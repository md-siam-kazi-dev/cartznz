import { Suspense } from "react";
import type { Metadata } from "next";
import { connection } from "next/server";

import { Container } from "@/components/shared/container";
import { Reveal } from "@/components/shared/reveal";
import { ProductGrid } from "@/features/products/components/product-grid";
import type { Product } from "@/types/product";

// TEMPORARY hydration bisect page — delete after diagnosis.
export const metadata: Metadata = {
  title: "Perf test C",
  robots: { index: false, follow: false },
};

const PRODUCTS: Product[] = Array.from({ length: 8 }, (_, i) => ({
  id: `test-${i}`,
  name: `Test Product ${i + 1}`,
  slug: `test-product-${i + 1}`,
  description: "Test",
  short_description: "Test",
  category_id: "cat",
  sku: `SKU-${i}`,
  images: [
    {
      url: "https://placehold.co/600x600/171717/ffffff/png?text=Test",
      alt: "Test",
      is_primary: true,
      sort_order: 0,
    },
  ],
  price: 2499,
  compare_at_price: 3499,
  currency: "USD",
  has_variants: false,
  variants: [],
  inventory: {
    quantity: 10,
    reserved: 0,
    track_inventory: true,
    low_stock_threshold: 3,
  },
  attributes: {},
  tags: [],
  status: "active",
  is_featured: false,
  seo: { title: "", description: "", keywords: [] },
  rating: { average: 0, count: 0 },
  created_at: "2026-12-04T00:00:00Z",
  updated_at: "2026-12-04T00:00:00Z",
}));

async function StreamedProducts() {
  await connection();
  await new Promise((r) => setTimeout(r, 300));
  return <ProductGrid products={PRODUCTS} />;
}

export default function PerfTestC() {
  return (
    <main className="flex flex-1 flex-col">
      <section className="border-b border-border">
        <Container className="flex flex-col items-start gap-6 py-20">
          <Reveal immediate>
            <h1 className="text-4xl font-bold">Perf test C</h1>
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
