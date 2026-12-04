import {
  adminDeleteReviewReplyAction,
  adminListReviewsAction,
  adminReplyReviewAction,
  adminSetReviewStatusAction,
  adminUpdateReviewReplyAction,
  createReviewAction,
  listProductReviewsAction,
  removeReviewAction,
  reviewEligibilityAction,
  updateReviewAction,
  type ReviewInput,
} from "@/actions/reviews";
import { unwrap } from "@/lib/api-error";

export type { ReviewInput };

/**
 * Review service — facade over the review Server Actions
 * (src/actions/reviews.ts). Product reviews — customer side + admin
 * moderation (Phase 5).
 */
export const reviewService = {
  listForProduct: async (productId: string, page = 1, limit = 10) =>
    unwrap(await listProductReviewsAction(productId, page, limit)),

  eligibility: async (productId: string) =>
    unwrap(await reviewEligibilityAction(productId)),

  create: async (productId: string, input: ReviewInput) =>
    unwrap(await createReviewAction(productId, input)),

  update: async (reviewId: string, input: Partial<ReviewInput>) =>
    unwrap(await updateReviewAction(reviewId, input)),

  remove: async (reviewId: string) => unwrap(await removeReviewAction(reviewId)),

  // Admin ---------------------------------------------------------------
  adminList: async (params: {
    status?: string;
    product_id?: string;
    rating?: number;
    page?: number;
    limit?: number;
  }) => unwrap(await adminListReviewsAction(params)),

  adminSetStatus: async (
    id: string,
    status: "approved" | "rejected" | "hidden",
  ) => unwrap(await adminSetReviewStatusAction(id, status)),

  adminReply: async (id: string, message: string) =>
    unwrap(await adminReplyReviewAction(id, message)),

  adminUpdateReply: async (id: string, message: string) =>
    unwrap(await adminUpdateReviewReplyAction(id, message)),

  adminDeleteReply: async (id: string) =>
    unwrap(await adminDeleteReviewReplyAction(id)),
};
