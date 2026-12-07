import {
  adminBlogStatsAction,
  adminCreateBlogCategoryAction,
  adminCreateBlogPostAction,
  adminCreateBlogTagAction,
  adminDeleteBlogCategoryAction,
  adminDeleteBlogPostAction,
  adminDeleteBlogTagAction,
  adminGetBlogPostAction,
  adminListBlogCategoriesAction,
  adminListBlogPostsAction,
  adminListBlogTagsAction,
  adminPublishBlogPostAction,
  adminScheduleBlogPostAction,
  adminUnpublishBlogPostAction,
  adminUpdateBlogCategoryAction,
  adminUpdateBlogPostAction,
  adminUpdateBlogTagAction,
  blogPostsForProductAction,
  getBlogPostAction,
  listBlogCategoriesAction,
  listBlogPostsAction,
  listBlogTagsAction,
} from "@/actions/blog";
import { unwrap } from "@/lib/api-error";
import type {
  AdminBlogListParams,
  BlogListParams,
  UpsertBlogPostInput,
} from "@/types/blog";

/** Blog service — facade over the blog Server Actions. */
export const blogService = {
  // Public
  list: async (params: BlogListParams = {}) =>
    unwrap(await listBlogPostsAction(params)),
  bySlug: async (slug: string) => unwrap(await getBlogPostAction(slug)),
  categories: async () => unwrap(await listBlogCategoriesAction()),
  tags: async () => unwrap(await listBlogTagsAction()),
  forProduct: async (productId: string) =>
    unwrap(await blogPostsForProductAction(productId)),

  // Admin
  adminStats: async () => unwrap(await adminBlogStatsAction()),
  adminList: async (params: AdminBlogListParams = {}) =>
    unwrap(await adminListBlogPostsAction(params)),
  adminGet: async (id: string) => unwrap(await adminGetBlogPostAction(id)),
  adminCreate: async (input: UpsertBlogPostInput) =>
    unwrap(await adminCreateBlogPostAction(input)),
  adminUpdate: async (id: string, input: UpsertBlogPostInput) =>
    unwrap(await adminUpdateBlogPostAction(id, input)),
  adminDelete: async (id: string) => unwrap(await adminDeleteBlogPostAction(id)),
  adminPublish: async (id: string) => unwrap(await adminPublishBlogPostAction(id)),
  adminUnpublish: async (id: string) =>
    unwrap(await adminUnpublishBlogPostAction(id)),
  adminSchedule: async (id: string, scheduledAt: string) =>
    unwrap(await adminScheduleBlogPostAction(id, scheduledAt)),
  adminCategories: async () => unwrap(await adminListBlogCategoriesAction()),
  adminCreateCategory: async (input: {
    name: string;
    slug?: string;
    description?: string;
  }) => unwrap(await adminCreateBlogCategoryAction(input)),
  adminUpdateCategory: async (
    id: string,
    input: { name: string; slug?: string; description?: string },
  ) => unwrap(await adminUpdateBlogCategoryAction(id, input)),
  adminDeleteCategory: async (id: string) =>
    unwrap(await adminDeleteBlogCategoryAction(id)),
  adminTags: async () => unwrap(await adminListBlogTagsAction()),
  adminCreateTag: async (input: { name: string; slug?: string }) =>
    unwrap(await adminCreateBlogTagAction(input)),
  adminUpdateTag: async (id: string, input: { name: string; slug?: string }) =>
    unwrap(await adminUpdateBlogTagAction(id, input)),
  adminDeleteTag: async (id: string) => unwrap(await adminDeleteBlogTagAction(id)),
};
