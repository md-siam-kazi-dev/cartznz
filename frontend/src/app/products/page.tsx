import { Suspense } from "react";
import Link from "next/link";

import { Container } from "@/components/shared/container";
import { EmptyState } from "@/components/shared/empty-state";
import { ProductsListingSkeleton } from "@/components/skeletons/product-skeletons";
import { Footer } from "@/components/storefront/footer";
import { Header } from "@/components/storefront/header";
import { Button } from "@/components/ui/button";
import {
  ProductFilters,
  type FilterValues,
} from "@/features/products/components/product-filters";
import { ProductGrid } from "@/features/products/components/product-grid";
import { categoryService } from "@/services/category.service";
import { productService } from "@/services/product.service";
import type { ProductListParams, ProductSort } from "@/types/product";

export const metadata = {
  title: "Shop all products",
  description: "Browse the Cartznz catalog. All prices in USD.",
  // Filter/sort query strings canonicalize to the plain listing URL.
  alternates: { canonical: "/products" },
};

const SORTS: ProductSort[] = [
  "newest",
  "price_asc",
  "price_desc",
  "best_selling",
  "highest_rated",
  "recommended",
];

type SearchParams = Record<string, string | string[] | undefined>;

function first(params: SearchParams, key: string): string | undefined {
  const v = params[key];
  return Array.isArray(v) ? v[0] : v;
}

function intParam(params: SearchParams, key: string): number | undefined {
  const raw = first(params, key);
  if (raw === undefined) return undefined;
  const n = Number(raw);
  return Number.isFinite(n) ? Math.trunc(n) : undefined;
}

export default function ProductsPage({
  searchParams,
}: {
  searchParams: Promise<SearchParams>;
}) {
  return (
    <>
      <Header />
      <main className="flex flex-1 flex-col">
        <Suspense
          fallback={
            <Container className="py-8">
              <ProductsListingSkeleton />
            </Container>
          }
        >
          <ListingContent searchParams={searchParams} />
        </Suspense>
      </main>
      <Footer />
    </>
  );
}

async function ListingContent({
  searchParams,
}: {
  searchParams: Promise<SearchParams>;
}) {
  const params = await searchParams;

  const query: ProductListParams = {
    q: first(params, "q"),
    category: first(params, "category"),
    minPrice: intParam(params, "minPrice"),
    maxPrice: intParam(params, "maxPrice"),
    availability: ((): ProductListParams["availability"] => {
      const v = first(params, "availability");
      return v === "in_stock" || v === "out_of_stock" ? v : undefined;
    })(),
    minRating: ((): number | undefined => {
      const raw = first(params, "minRating");
      const n = raw === undefined ? NaN : Number(raw);
      return Number.isFinite(n) ? n : undefined;
    })(),
    onSale: first(params, "onSale") === "true" ? true : undefined,
    featured: first(params, "featured") === "true" ? true : undefined,
    sort: ((): ProductSort | undefined => {
      const v = first(params, "sort");
      return SORTS.includes(v as ProductSort) ? (v as ProductSort) : undefined;
    })(),
    page: intParam(params, "page") ?? 1,
    limit: 20,
  };

  const current: FilterValues = {
    q: query.q,
    category: query.category,
    minPrice: query.minPrice !== undefined ? String(query.minPrice) : undefined,
    maxPrice: query.maxPrice !== undefined ? String(query.maxPrice) : undefined,
    availability: query.availability,
    minRating: query.minRating !== undefined ? String(query.minRating) : undefined,
    onSale: query.onSale ? "true" : undefined,
    featured: query.featured ? "true" : undefined,
    sort: query.sort,
  };

  let result: Awaited<ReturnType<typeof productService.list>> | null = null;
  let categories: Awaited<ReturnType<typeof categoryService.list>> = [];
  try {
    [result, categories] = await Promise.all([
      productService.list(query),
      categoryService.list().catch(() => []),
    ]);
  } catch {
    result = null;
  }

  const pageHref = (page: number) => {
    const sp = new URLSearchParams();
    for (const [key, value] of Object.entries(current)) {
      if (value !== undefined) sp.set(key, value);
    }
    if (page > 1) sp.set("page", String(page));
    const qs = sp.toString();
    return qs ? `/products?${qs}` : "/products";
  };

  const activeCategory = categories.find((c) => c.slug === query.category);

  return (
        <Container className="py-8">
          <nav className="mb-2 text-sm text-muted-foreground" aria-label="Breadcrumb">
            <Link href="/" className="hover:underline">
              Home
            </Link>{" "}
            / <span className="text-foreground">Products</span>
            {activeCategory && (
              <>
                {" "}
                / <span className="text-foreground">{activeCategory.name}</span>
              </>
            )}
          </nav>
          <h1 className="mb-2 text-3xl font-semibold tracking-tight">
            {query.q
              ? `Results for “${query.q}”`
              : activeCategory
                ? activeCategory.name
                : "All products"}
          </h1>
          {result && (
            <p className="mb-6 text-sm text-muted-foreground">
              {result.pagination.total_items}{" "}
              {result.pagination.total_items === 1 ? "product" : "products"}
            </p>
          )}

          <div className="flex flex-col lg:flex-row lg:gap-8">
            <ProductFilters categories={categories} current={current} />
            <div className="min-w-0 flex-1">
              {result === null ? (
                <EmptyState
                  title="Could not load products"
                  description="The store API is unreachable right now. Please try again shortly."
                />
              ) : result.items.length === 0 ? (
                <EmptyState
                  title="No products found"
                  description="Try adjusting your search or filters."
                  action={
                    <Button asChild variant="outline">
                      <Link href="/products">Clear all filters</Link>
                    </Button>
                  }
                />
              ) : (
                <>
                  <ProductGrid products={result.items} />
                  {result.pagination.total_pages > 1 && (
                    <nav
                      className="mt-8 flex items-center justify-center gap-3"
                      aria-label="Pagination"
                    >
                      {result.pagination.page > 1 && (
                        <Button asChild variant="outline" size="sm">
                          <Link href={pageHref(result.pagination.page - 1)}>
                            Previous
                          </Link>
                        </Button>
                      )}
                      <span className="text-sm text-muted-foreground">
                        Page {result.pagination.page} of{" "}
                        {result.pagination.total_pages}
                      </span>
                      {result.pagination.page < result.pagination.total_pages && (
                        <Button asChild variant="outline" size="sm">
                          <Link href={pageHref(result.pagination.page + 1)}>
                            Next
                          </Link>
                        </Button>
                      )}
                    </nav>
                  )}
                </>
              )}
            </div>
          </div>
        </Container>
  );
}
