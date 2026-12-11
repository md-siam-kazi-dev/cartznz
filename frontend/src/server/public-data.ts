import "server-only";

import { cacheLife } from "next/cache";

import { backendPublicGet } from "@/server/backend";
import type { Paginated } from "@/types/api";
import type {
  BlogCategory,
  BlogPostSummary,
  BlogTag,
} from "@/types/blog";
import type { Category, Product } from "@/types/product";

/**
 * Cached public catalog/blog reads for Server Components.
 *
 * Why: pages that stream uncached data behind a Suspense hole (or
 * await it per request) report a React hydration mismatch under
 * PageSpeed in this Next/React version, while prerendered pages are
 * clean — proven with bisect pages (static grid 100, streamed grid
 * 96, cached grid 100). Serving public data from the Next cache
 * prerenders these pages like static ones and is faster for real
 * visitors too. Freshness: cacheLife("minutes") revalidates about
 * once a minute, so admin edits and new posts appear within ~1 min.
 *
 * Only anonymous public endpoints belong here — backendPublicGet
 * never reads cookies, which "use cache" requires. Anything
 * user-specific stays on the cookie-forwarding client.
 */

function toQuery(params: object): string {
  const query = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value === undefined || value === null) continue;
    query.set(key, String(value));
  }
  const qs = query.toString();
  return qs ? `?${qs}` : "";
}

export async function getCategories(): Promise<Category[]> {
  "use cache";
  cacheLife("minutes");
  return backendPublicGet<Category[]>("/categories");
}

export async function getFeaturedProducts(): Promise<Product[]> {
  "use cache";
  cacheLife("minutes");
  return backendPublicGet<Product[]>("/products/featured");
}

export async function getBestSellingProducts(): Promise<Product[]> {
  "use cache";
  cacheLife("minutes");
  return backendPublicGet<Product[]>("/products/best-selling");
}

export async function getProductList(
  params: Record<string, string | number | boolean | undefined>,
): Promise<Paginated<Product>> {
  "use cache";
  cacheLife("minutes");
  return backendPublicGet<Paginated<Product>>(`/products${toQuery(params)}`);
}

export async function getProductBySlug(slug: string): Promise<Product> {
  "use cache";
  cacheLife("minutes");
  return backendPublicGet<Product>(`/products/${encodeURIComponent(slug)}`);
}

export async function getRelatedProducts(slug: string): Promise<Product[]> {
  "use cache";
  cacheLife("minutes");
  return backendPublicGet<Product[]>(
    `/products/${encodeURIComponent(slug)}/related`,
  );
}

export async function getBlogPosts(
  params: Record<string, string | number | boolean | undefined>,
): Promise<Paginated<BlogPostSummary>> {
  "use cache";
  cacheLife("minutes");
  return backendPublicGet<Paginated<BlogPostSummary>>(
    `/blog/posts${toQuery(params)}`,
  );
}

export async function getBlogCategories(): Promise<BlogCategory[]> {
  "use cache";
  cacheLife("minutes");
  return backendPublicGet<BlogCategory[]>("/blog/categories");
}

export async function getBlogTags(): Promise<BlogTag[]> {
  "use cache";
  cacheLife("minutes");
  return backendPublicGet<BlogTag[]>("/blog/tags");
}
