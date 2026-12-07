"use server";

/**
 * Blog Server Actions — BFF pattern like every other action
 * module: the browser talks only to this Next.js server, which
 * forwards cookies to the Rust backend. Public reads are
 * unauthenticated on the backend; admin writes rely on the
 * backend's AdminUser gate (the admin layout gate is only UX).
 */
import { backend, runAction } from "@/server/backend";
import type { Paginated } from "@/types/api";
import type {
  AdminBlogListParams,
  BlogCategory,
  BlogListParams,
  BlogPostAdmin,
  BlogPostDetail,
  BlogPostSummary,
  BlogStats,
  BlogTag,
  UpsertBlogPostInput,
} from "@/types/blog";

function listQuery(params: BlogListParams): string {
  const query = new URLSearchParams();
  if (params.page) query.set("page", String(params.page));
  if (params.limit) query.set("limit", String(params.limit));
  if (params.category) query.set("category", params.category);
  if (params.tag) query.set("tag", params.tag);
  if (params.q) query.set("q", params.q);
  if (params.sort) query.set("sort", params.sort);
  if (params.featured) query.set("featured", "true");
  const qs = query.toString();
  return qs ? `?${qs}` : "";
}

// ---------------------------------------------------------------------------
// Public
// ---------------------------------------------------------------------------

export async function listBlogPostsAction(params: BlogListParams = {}) {
  return runAction(() =>
    backend.get<Paginated<BlogPostSummary>>(`/blog/posts${listQuery(params)}`),
  );
}

export async function getBlogPostAction(slug: string) {
  return runAction(() =>
    backend.get<BlogPostDetail>(`/blog/posts/${encodeURIComponent(slug)}`),
  );
}

export async function listBlogCategoriesAction() {
  return runAction(() => backend.get<BlogCategory[]>("/blog/categories"));
}

export async function listBlogTagsAction() {
  return runAction(() => backend.get<BlogTag[]>("/blog/tags"));
}

export async function blogPostsForProductAction(productId: string) {
  return runAction(() =>
    backend.get<BlogPostSummary[]>(
      `/blog/posts/by-product/${encodeURIComponent(productId)}`,
    ),
  );
}

// ---------------------------------------------------------------------------
// Admin
// ---------------------------------------------------------------------------

export async function adminBlogStatsAction() {
  return runAction(() => backend.get<BlogStats>("/admin/blog/stats"));
}

export async function adminListBlogPostsAction(params: AdminBlogListParams = {}) {
  const query = new URLSearchParams();
  if (params.page) query.set("page", String(params.page));
  if (params.limit) query.set("limit", String(params.limit));
  if (params.status) query.set("status", params.status);
  if (params.q) query.set("q", params.q);
  const qs = query.toString();
  return runAction(() =>
    backend.get<Paginated<BlogPostSummary>>(`/admin/blog/posts${qs ? `?${qs}` : ""}`),
  );
}

export async function adminGetBlogPostAction(id: string) {
  return runAction(() =>
    backend.get<BlogPostAdmin>(`/admin/blog/posts/${encodeURIComponent(id)}`),
  );
}

export async function adminCreateBlogPostAction(input: UpsertBlogPostInput) {
  return runAction(() => backend.post<BlogPostAdmin>("/admin/blog/posts", input));
}

export async function adminUpdateBlogPostAction(id: string, input: UpsertBlogPostInput) {
  return runAction(() =>
    backend.put<BlogPostAdmin>(`/admin/blog/posts/${encodeURIComponent(id)}`, input),
  );
}

export async function adminDeleteBlogPostAction(id: string) {
  return runAction(() =>
    backend.delete<null>(`/admin/blog/posts/${encodeURIComponent(id)}`),
  );
}

export async function adminPublishBlogPostAction(id: string) {
  return runAction(() =>
    backend.post<BlogPostAdmin>(`/admin/blog/posts/${encodeURIComponent(id)}/publish`),
  );
}

export async function adminUnpublishBlogPostAction(id: string) {
  return runAction(() =>
    backend.post<BlogPostAdmin>(`/admin/blog/posts/${encodeURIComponent(id)}/unpublish`),
  );
}

export async function adminScheduleBlogPostAction(id: string, scheduledAt: string) {
  return runAction(() =>
    backend.post<BlogPostAdmin>(`/admin/blog/posts/${encodeURIComponent(id)}/schedule`, {
      scheduledAt,
    }),
  );
}

export async function adminListBlogCategoriesAction() {
  return runAction(() => backend.get<BlogCategory[]>("/admin/blog/categories"));
}

export async function adminCreateBlogCategoryAction(input: {
  name: string;
  slug?: string;
  description?: string;
}) {
  return runAction(() => backend.post<BlogCategory>("/admin/blog/categories", input));
}

export async function adminUpdateBlogCategoryAction(
  id: string,
  input: { name: string; slug?: string; description?: string },
) {
  return runAction(() =>
    backend.put<BlogCategory>(`/admin/blog/categories/${encodeURIComponent(id)}`, input),
  );
}

export async function adminDeleteBlogCategoryAction(id: string) {
  return runAction(() =>
    backend.delete<null>(`/admin/blog/categories/${encodeURIComponent(id)}`),
  );
}

export async function adminListBlogTagsAction() {
  return runAction(() => backend.get<BlogTag[]>("/admin/blog/tags"));
}

export async function adminCreateBlogTagAction(input: { name: string; slug?: string }) {
  return runAction(() => backend.post<BlogTag>("/admin/blog/tags", input));
}

export async function adminUpdateBlogTagAction(
  id: string,
  input: { name: string; slug?: string },
) {
  return runAction(() =>
    backend.put<BlogTag>(`/admin/blog/tags/${encodeURIComponent(id)}`, input),
  );
}

export async function adminDeleteBlogTagAction(id: string) {
  return runAction(() =>
    backend.delete<null>(`/admin/blog/tags/${encodeURIComponent(id)}`),
  );
}
