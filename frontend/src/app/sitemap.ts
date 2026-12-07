import type { MetadataRoute } from "next";
import { connection } from "next/server";

import { APP_URL } from "@/constants";
import { backend } from "@/server/backend";
import type { Paginated } from "@/types/api";
import type { BlogCategory, BlogPostSummary, BlogTag } from "@/types/blog";
import type { Category, Product } from "@/types/product";

/**
 * Sitemap (DESIGN.md §25): static storefront routes plus every active
 * product and category listing URL from the API.
 *
 * Generated per request (via `connection()`, the Cache Components
 * idiom) so a freshly deployed frontend never serves a stale
 * build-time snapshot. Catalog data is fetched server-side through the
 * server-only backend client (src/server/backend.ts) — the backend URL
 * is a server-only env var and never reaches the browser. If the API is
 * unreachable, the sitemap degrades to the static routes instead of
 * failing — a partial sitemap is better than none, and the next request
 * retries the API.
 */

const MAX_PRODUCT_PAGES = 20; // 20 × 100 = 2,000 products, far above launch catalog size
const PAGE_SIZE = 100;

async function fetchJson<T>(path: string): Promise<T | null> {
  try {
    return await backend.get<T>(path);
  } catch {
    return null;
  }
}

async function fetchProducts(): Promise<Product[]> {
  const products: Product[] = [];
  for (let page = 1; page <= MAX_PRODUCT_PAGES; page++) {
    const data = await fetchJson<Paginated<Product>>(
      `/products?page=${page}&limit=${PAGE_SIZE}`,
    );
    if (!data) break;
    products.push(...data.items);
    if (page >= data.pagination.total_pages) break;
  }
  return products;
}

async function fetchBlogPosts(): Promise<BlogPostSummary[]> {
  const posts: BlogPostSummary[] = [];
  for (let page = 1; page <= MAX_PRODUCT_PAGES; page++) {
    const data = await fetchJson<Paginated<BlogPostSummary>>(
      `/blog/posts?page=${page}&limit=${PAGE_SIZE}`,
    );
    if (!data) break;
    posts.push(...data.items);
    if (page >= data.pagination.total_pages) break;
  }
  return posts;
}

export default async function sitemap(): Promise<MetadataRoute.Sitemap> {
  // Defer to request time: the catalog is fetched live from the API.
  await connection();

  const staticRoutes: MetadataRoute.Sitemap = [
    { url: `${APP_URL}/`, changeFrequency: "daily", priority: 1 },
    { url: `${APP_URL}/products`, changeFrequency: "daily", priority: 0.9 },
    { url: `${APP_URL}/blog`, changeFrequency: "daily", priority: 0.8 },
  ];

  const [products, categories, blogPosts, blogCategories, blogTags] =
    await Promise.all([
      fetchProducts(),
      fetchJson<Category[]>("/categories"),
      fetchBlogPosts(),
      fetchJson<BlogCategory[]>("/blog/categories"),
      fetchJson<BlogTag[]>("/blog/tags"),
    ]);

  const productRoutes: MetadataRoute.Sitemap = products.map((product) => ({
    url: `${APP_URL}/products/${product.slug}`,
    lastModified: product.updated_at ? new Date(product.updated_at) : undefined,
    changeFrequency: "weekly",
    priority: 0.8,
  }));

  // Category landing = the listing page filtered by that category.
  const categoryRoutes: MetadataRoute.Sitemap = (categories ?? []).map(
    (category) => ({
      url: `${APP_URL}/products?category=${encodeURIComponent(category.slug)}`,
      lastModified: category.updated_at
        ? new Date(category.updated_at)
        : undefined,
      changeFrequency: "weekly",
      priority: 0.7,
    }),
  );

  // Blog URLs: the public API only ever returns published (or
  // due-scheduled) articles, so drafts can never leak in here.
  const blogPostRoutes: MetadataRoute.Sitemap = blogPosts.map((post) => ({
    url: `${APP_URL}/blog/${post.slug}`,
    lastModified: post.updatedAt ? new Date(post.updatedAt) : undefined,
    changeFrequency: "weekly",
    priority: 0.7,
  }));
  const blogCategoryRoutes: MetadataRoute.Sitemap = (blogCategories ?? [])
    .filter((category) => category.postCount > 0)
    .map((category) => ({
      url: `${APP_URL}/blog/category/${category.slug}`,
      changeFrequency: "weekly",
      priority: 0.5,
    }));
  const blogTagRoutes: MetadataRoute.Sitemap = (blogTags ?? [])
    .filter((tag) => tag.postCount > 0)
    .map((tag) => ({
      url: `${APP_URL}/blog/tag/${tag.slug}`,
      changeFrequency: "weekly",
      priority: 0.4,
    }));

  return [
    ...staticRoutes,
    ...categoryRoutes,
    ...productRoutes,
    ...blogPostRoutes,
    ...blogCategoryRoutes,
    ...blogTagRoutes,
  ];
}
