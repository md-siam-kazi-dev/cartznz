"use server";

/** Review Server Actions — customer side + admin moderation (Phase 5). */
import { backend, runAction } from "@/server/backend";
import type { Paginated } from "@/types/api";
import type {
  PublicReviewList,
  Review,
  ReviewEligibility,
} from "@/types/admin";

export interface ReviewInput {
  rating: number;
  title?: string | null;
  comment: string;
  images?: string[];
}

function toQuery(params: object): string {
  const query = new URLSearchParams();
  for (const [key, value] of Object.entries(params)) {
    if (value !== undefined && value !== null && value !== "") {
      query.set(key, String(value));
    }
  }
  const qs = query.toString();
  return qs ? `?${qs}` : "";
}

export async function listProductReviewsAction(
  productId: string,
  page = 1,
  limit = 10,
) {
  return runAction(() =>
    backend.get<PublicReviewList>(
      `/products/${productId}/reviews?page=${page}&limit=${limit}`,
    ),
  );
}

export async function reviewEligibilityAction(productId: string) {
  return runAction(() =>
    backend.get<ReviewEligibility>(
      `/products/${productId}/reviews/eligibility`,
    ),
  );
}

export async function createReviewAction(
  productId: string,
  input: ReviewInput,
) {
  return runAction(() =>
    backend.post<Review>(`/products/${productId}/reviews`, input),
  );
}

export async function updateReviewAction(
  reviewId: string,
  input: Partial<ReviewInput>,
) {
  return runAction(() => backend.patch<Review>(`/reviews/${reviewId}`, input));
}

export async function removeReviewAction(reviewId: string) {
  return runAction(() =>
    backend.delete<{ deleted: boolean }>(`/reviews/${reviewId}`),
  );
}

// Admin ------------------------------------------------------------------

export async function adminListReviewsAction(params: {
  status?: string;
  product_id?: string;
  rating?: number;
  page?: number;
  limit?: number;
}) {
  return runAction(() =>
    backend.get<Paginated<Review>>(`/admin/reviews${toQuery(params)}`),
  );
}

export async function adminSetReviewStatusAction(
  id: string,
  status: "approved" | "rejected" | "hidden",
) {
  return runAction(() =>
    backend.patch<Review>(`/admin/reviews/${id}/status`, { status }),
  );
}

export async function adminReplyReviewAction(id: string, message: string) {
  return runAction(() =>
    backend.post<Review>(`/admin/reviews/${id}/reply`, { message }),
  );
}

export async function adminUpdateReviewReplyAction(
  id: string,
  message: string,
) {
  return runAction(() =>
    backend.patch<Review>(`/admin/reviews/${id}/reply`, { message }),
  );
}

export async function adminDeleteReviewReplyAction(id: string) {
  return runAction(() => backend.delete<Review>(`/admin/reviews/${id}/reply`));
}
