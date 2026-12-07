/**
 * Blog types — mirror the Rust blog module's API shapes
 * (backend/src/modules/blog/dto.rs). Dates arrive as ISO strings.
 */

export interface BlogNamedRef {
  id: string;
  name: string;
  slug: string;
}

export interface BlogRelatedProduct {
  id: string;
  name: string;
  slug: string;
  /** Integer USD cents. */
  price: number;
  image: string | null;
}

export interface BlogPostSummary {
  id: string;
  title: string;
  slug: string;
  excerpt: string;
  featuredImage: string | null;
  authorName: string;
  categories: BlogNamedRef[];
  tags: BlogNamedRef[];
  status: string;
  publishedAt: string | null;
  readingTimeMinutes: number;
  viewCount: number;
  featured: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface BlogSeo {
  metaTitle?: string | null;
  metaDescription?: string | null;
  focusKeyword?: string | null;
  canonicalUrl?: string | null;
  ogImage?: string | null;
  noIndex?: boolean;
}

export interface BlogPostDetail {
  // BlogPostSummary fields, flattened by the API:
  id: string;
  title: string;
  slug: string;
  excerpt: string;
  featuredImage: string | null;
  authorName: string;
  categories: BlogNamedRef[];
  tags: BlogNamedRef[];
  status: string;
  publishedAt: string | null;
  readingTimeMinutes: number;
  viewCount: number;
  featured: boolean;
  createdAt: string;
  updatedAt: string;
  // Detail-only fields:
  contentHtml: string;
  seo: BlogSeo;
  relatedProducts: BlogRelatedProduct[];
  relatedPosts: BlogPostSummary[];
  previous: BlogPostSummary | null;
  next: BlogPostSummary | null;
}

/** The admin edit-form shape: raw ids, full body, SEO. */
export interface BlogPostAdmin {
  id: string;
  title: string;
  slug: string;
  excerpt: string;
  contentHtml: string;
  featuredImage: string | null;
  authorName: string;
  categoryIds: string[];
  tagIds: string[];
  relatedProductIds: string[];
  status: string;
  publishedAt: string | null;
  scheduledAt: string | null;
  readingTimeMinutes: number;
  viewCount: number;
  featured: boolean;
  seo: BlogSeo;
  createdAt: string;
  updatedAt: string;
}

export interface BlogCategory {
  id: string;
  name: string;
  slug: string;
  description: string;
  postCount: number;
}

export interface BlogTag {
  id: string;
  name: string;
  slug: string;
  postCount: number;
}

export interface BlogStats {
  total: number;
  published: number;
  drafts: number;
  scheduled: number;
  recentlyUpdated: BlogPostSummary[];
  mostViewed: BlogPostSummary[];
}

export interface BlogListParams {
  page?: number;
  limit?: number;
  category?: string;
  tag?: string;
  q?: string;
  sort?: "latest" | "popular" | "trending";
  featured?: boolean;
}

export interface AdminBlogListParams {
  page?: number;
  limit?: number;
  status?: string;
  q?: string;
}

export interface UpsertBlogPostInput {
  title: string;
  slug?: string;
  excerpt?: string;
  contentHtml: string;
  featuredImage?: string | null;
  categoryIds: string[];
  tagIds: string[];
  relatedProductIds: string[];
  featured: boolean;
  status?: string;
  scheduledAt?: string | null;
  seo: BlogSeo;
}
