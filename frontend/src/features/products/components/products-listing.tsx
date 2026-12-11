"use client";

import {
  useCallback,
  useEffect,
  useRef,
  useState,
  useSyncExternalStore,
} from "react";
import Link from "next/link";

import { listProductsAction } from "@/actions/catalog";
import { Container } from "@/components/shared/container";
import { EmptyState } from "@/components/shared/empty-state";
import { Button } from "@/components/ui/button";
import { unwrap } from "@/lib/api-error";
import type { Paginated } from "@/types/api";
import type {
  Category,
  Product,
  ProductListParams,
  ProductSort,
} from "@/types/product";
import {
  ProductFilters,
  type FilterValues,
} from "./product-filters";
import { ProductGrid } from "./product-grid";

/**
 * Product listing with in-place filtering.
 *
 * The page prerenders statically with the default listing (cached
 * server data). Reading searchParams on the server made the route
 * stream per request, which reports a hydration mismatch under
 * PageSpeed in this Next/React version — so filter state lives
 * here instead: initial params are read from the URL after mount,
 * changes fetch through the Server Action and update the URL with
 * history.replaceState (shareable links keep working, no RSC
 * navigation, no streamed hole).
 */

const SORTS: ProductSort[] = [
  "newest",
  "price_asc",
  "price_desc",
  "best_selling",
  "highest_rated",
  "recommended",
];

const PAGE_LIMIT = 20;

function parseValues(params: URLSearchParams): FilterValues {
  const get = (key: string) => params.get(key) ?? undefined;
  return {
    q: get("q"),
    category: get("category"),
    minPrice: get("minPrice"),
    maxPrice: get("maxPrice"),
    availability: get("availability"),
    minRating: get("minRating"),
    onSale: get("onSale"),
    featured: get("featured"),
    sort: get("sort"),
  };
}

function toQuery(values: FilterValues, page: number): ProductListParams {
  const int = (v?: string) => {
    const n = v === undefined ? NaN : Number(v);
    return Number.isFinite(n) ? n : undefined;
  };
  return {
    q: values.q,
    category: values.category,
    minPrice: int(values.minPrice),
    maxPrice: int(values.maxPrice),
    availability:
      values.availability === "in_stock" ||
      values.availability === "out_of_stock"
        ? values.availability
        : undefined,
    minRating: int(values.minRating),
    onSale: values.onSale === "true" ? true : undefined,
    featured: values.featured === "true" ? true : undefined,
    sort: SORTS.includes(values.sort as ProductSort)
      ? (values.sort as ProductSort)
      : undefined,
    page,
    limit: PAGE_LIMIT,
  };
}

function toUrl(values: FilterValues, page: number): string {
  const params = new URLSearchParams();
  for (const [key, value] of Object.entries(values)) {
    if (value !== undefined && value !== "") params.set(key, value);
  }
  if (page > 1) params.set("page", String(page));
  const qs = params.toString();
  return qs ? `/products?${qs}` : "/products";
}

export function ProductsListing({
  initialResult,
  categories,
}: {
  initialResult: Paginated<Product> | null;
  categories: Category[];
}) {
  // Deep-link params, read once on the client (empty during SSR so
  // hydration matches the prerendered default listing).
  const initialSearch = useSyncExternalStore(
    () => () => {},
    () => window.location.search,
    () => "",
  );
  const [values, setValues] = useState<FilterValues | null>(null);
  const currentValues =
    values ?? parseValues(new URLSearchParams(initialSearch));
  const [result, setResult] = useState(initialResult);
  const [loading, setLoading] = useState(false);
  const requestId = useRef(0);

  const load = useCallback(async (next: FilterValues, page: number) => {
    const id = ++requestId.current;
    setLoading(true);
    try {
      const data = unwrap(await listProductsAction(toQuery(next, page)));
      if (requestId.current === id) setResult(data);
    } catch {
      if (requestId.current === id) setResult(null);
    } finally {
      if (requestId.current === id) setLoading(false);
    }
  }, []);

  // Deep links (/products?category=…&q=…) load their filters once.
  const deepLinkLoaded = useRef(false);
  useEffect(() => {
    if (deepLinkLoaded.current || !initialSearch) return;
    deepLinkLoaded.current = true;
    const params = new URLSearchParams(initialSearch);
    const page = Math.max(1, Number(params.get("page")) || 1);
    void load(parseValues(params), page);
  }, [initialSearch, load]);

  const apply = useCallback(
    (next: FilterValues) => {
      setValues(next);
      window.history.replaceState(null, "", toUrl(next, 1));
      void load(next, 1);
    },
    [load],
  );

  const goToPage = useCallback(
    (page: number) => {
      window.history.replaceState(null, "", toUrl(currentValues, page));
      void load(currentValues, page);
    },
    [load, currentValues],
  );

  const activeCategory = categories.find((c) => c.slug === currentValues.category);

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
        {currentValues.q
          ? `Results for “${currentValues.q}”`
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
        <ProductFilters
          key={JSON.stringify(currentValues)}
          categories={categories}
          current={currentValues}
          onApply={apply}
        />
        <div className="min-w-0 flex-1" aria-busy={loading}>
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
                <Button
                  variant="outline"
                  onClick={() => apply(currentValues.q ? { q: currentValues.q } : {})}
                >
                  Clear all filters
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
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => goToPage(result.pagination.page - 1)}
                    >
                      Previous
                    </Button>
                  )}
                  <span className="text-sm text-muted-foreground">
                    Page {result.pagination.page} of{" "}
                    {result.pagination.total_pages}
                  </span>
                  {result.pagination.page < result.pagination.total_pages && (
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => goToPage(result.pagination.page + 1)}
                    >
                      Next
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
