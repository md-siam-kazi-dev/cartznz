import { apiClient } from "@/services/api-client";
import type { Paginated } from "@/types/api";
import type {
  PublicReviewList,
  Review,
  ReviewEligibility,
} from "@/types/admin";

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

export interface ReviewInput {
  rating: number;
  title?: string | null;
  comment: string;
  images?: string[];
}

/** Product reviews — customer side + admin moderation (Phase 5). */
export const reviewService = {
  listForProduct: (productId: string, page = 1, limit = 10) =>
    apiClient.get<PublicReviewList>(
      `/products/${productId}/reviews?page=${page}&limit=${limit}`,
    ),

  eligibility: (productId: string) =>
    apiClient.get<ReviewEligibility>(`/products/${productId}/reviews/eligibility`),

  create: (productId: string, input: ReviewInput) =>
    apiClient.post<Review>(`/products/${productId}/reviews`, input),

  update: (reviewId: string, input: Partial<ReviewInput>) =>
    apiClient.patch<Review>(`/reviews/${reviewId}`, input),

  remove: (reviewId: string) =>
    apiClient.delete<{ deleted: boolean }>(`/reviews/${reviewId}`),

  // Admin ---------------------------------------------------------------
  adminList: (params: {
    status?: string;
    product_id?: string;
    rating?: number;
    page?: number;
    limit?: number;
  }) => apiClient.get<Paginated<Review>>(`/admin/reviews${toQuery(params)}`),

  adminSetStatus: (id: string, status: "approved" | "rejected" | "hidden") =>
    apiClient.patch<Review>(`/admin/reviews/${id}/status`, { status }),

  adminReply: (id: string, message: string) =>
    apiClient.post<Review>(`/admin/reviews/${id}/reply`, { message }),

  adminUpdateReply: (id: string, message: string) =>
    apiClient.patch<Review>(`/admin/reviews/${id}/reply`, { message }),

  adminDeleteReply: (id: string) =>
    apiClient.delete<Review>(`/admin/reviews/${id}/reply`),
};
