import { ProductsListing } from "@/features/products/components/products-listing";
import { getCategories, getProductList } from "@/server/public-data";

export const metadata = {
  title: "Shop all products",
  description: "Browse the Cartznz catalog. All prices in USD.",
  // Filter/sort query strings canonicalize to the plain listing URL.
  alternates: { canonical: "/products" },
};

/**
 * Prerendered statically with the default listing from the cached
 * public-data layer. Filter/sort/search state is handled client-side
 * by ProductsListing (deep links included) so this route never
 * streams per request.
 */
export default async function ProductsPage() {
  const [result, categories] = await Promise.all([
    getProductList({ page: 1, limit: 20 }).catch(() => null),
    getCategories().catch(() => []),
  ]);

  return (
    <main className="flex flex-1 flex-col">
      <ProductsListing initialResult={result} categories={categories} />
    </main>
  );
}
