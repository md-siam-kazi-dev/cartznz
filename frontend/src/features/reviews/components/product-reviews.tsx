"use client";

import { useState } from "react";
import Link from "next/link";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { BadgeCheck, Star } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { ReviewsSkeleton } from "@/components/skeletons/product-skeletons";
import { Skeleton } from "@/components/ui/skeleton";
import { useCurrentUser } from "@/hooks/use-current-user";
import { ApiError } from "@/lib/api-error";
import { reviewService, type ReviewInput } from "@/services/review.service";
import type { Review } from "@/types/admin";
import { cn } from "@/lib/utils";

function errorMessage(error: unknown): string {
  if (error instanceof ApiError) return error.message;
  return "Something went wrong. Please try again.";
}

export function Stars({
  rating,
  className,
}: {
  rating: number;
  className?: string;
}) {
  return (
    <span
      className={cn("inline-flex items-center gap-0.5", className)}
      role="img"
      aria-label={`Rated ${rating} out of 5 stars`}
    >
      {[1, 2, 3, 4, 5].map((star) => (
        <Star
          key={star}
          className={cn(
            "size-4",
            star <= Math.round(rating)
              ? "fill-amber-400 text-amber-400"
              : "fill-muted text-muted-foreground/40",
          )}
        />
      ))}
    </span>
  );
}

function ReviewForm({
  initial,
  onSubmit,
  submitLabel,
}: {
  initial?: Review;
  onSubmit: (input: ReviewInput) => Promise<void>;
  submitLabel: string;
}) {
  const [rating, setRating] = useState(initial?.rating ?? 5);
  const [title, setTitle] = useState(initial?.title ?? "");
  const [comment, setComment] = useState(initial?.comment ?? "");
  const [submitting, setSubmitting] = useState(false);

  async function handleSubmit(event: React.FormEvent) {
    event.preventDefault();
    if (comment.trim() === "") {
      toast.error("Please write a few words about the product.");
      return;
    }
    setSubmitting(true);
    try {
      await onSubmit({
        rating,
        title: title.trim() || null,
        comment: comment.trim(),
      });
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <form onSubmit={handleSubmit} className="flex flex-col gap-3">
      <div>
        <span className="text-sm font-medium" id="review-rating-label">
          Your rating
        </span>
        <div
          className="mt-1 flex gap-1"
          role="radiogroup"
          aria-labelledby="review-rating-label"
        >
          {[1, 2, 3, 4, 5].map((value) => (
            <button
              key={value}
              type="button"
              role="radio"
              aria-checked={rating === value}
              aria-label={`${value} star${value === 1 ? "" : "s"}`}
              onClick={() => setRating(value)}
              className="rounded p-0.5 hover:bg-accent"
            >
              <Star
                className={cn(
                  "size-6",
                  value <= rating
                    ? "fill-amber-400 text-amber-400"
                    : "fill-muted text-muted-foreground/40",
                )}
              />
            </button>
          ))}
        </div>
      </div>
      <div>
        <label htmlFor="review-title" className="text-sm font-medium">
          Title (optional)
        </label>
        <input
          id="review-title"
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          maxLength={120}
          className="mt-1 h-10 w-full rounded-md border border-input bg-background px-3 text-sm"
        />
      </div>
      <div>
        <label htmlFor="review-comment" className="text-sm font-medium">
          Your review
        </label>
        <textarea
          id="review-comment"
          value={comment}
          onChange={(e) => setComment(e.target.value)}
          rows={4}
          maxLength={2000}
          required
          className="mt-1 w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
        />
      </div>
      <Button type="submit" disabled={submitting} className="self-start">
        {submitting ? "Submitting…" : submitLabel}
      </Button>
    </form>
  );
}

function ReviewCard({ review }: { review: Review }) {
  return (
    <article className="border-b border-border py-5 last:border-0">
      <div className="flex flex-wrap items-center gap-2">
        <Stars rating={review.rating} />
        <span className="text-sm font-medium">
          {review.user_name || "Verified customer"}
        </span>
        {review.is_verified_purchase && (
          <span className="inline-flex items-center gap-1 text-xs font-medium text-green-800">
            <BadgeCheck className="size-3.5" /> Verified purchase
          </span>
        )}
        <span className="ml-auto text-xs text-muted-foreground">
          {new Intl.DateTimeFormat("en-GB", {
            day: "numeric",
            month: "short",
            year: "numeric",
            timeZone: "UTC",
          }).format(new Date(review.created_at))}
        </span>
      </div>
      {review.title && (
        <h3 className="mt-2 font-semibold">{review.title}</h3>
      )}
      <p className="mt-1 whitespace-pre-line text-sm text-foreground/90">
        {review.comment}
      </p>
      {review.admin_response && (
        <div className="mt-3 rounded-lg border border-border bg-muted/50 px-4 py-3">
          <p className="text-xs font-semibold uppercase tracking-wide text-muted-foreground">
            Response from the store
          </p>
          <p className="mt-1 whitespace-pre-line text-sm">
            {review.admin_response.message}
          </p>
          <p className="mt-1 text-xs text-muted-foreground">
            {new Date(review.admin_response.responded_at).toLocaleDateString()}
          </p>
        </div>
      )}
    </article>
  );
}

export function ProductReviews({ productId }: { productId: string }) {
  const queryClient = useQueryClient();
  const [page, setPage] = useState(1);
  const [editing, setEditing] = useState(false);
  const { data: user } = useCurrentUser();

  const list = useQuery({
    queryKey: ["reviews", productId, page],
    queryFn: () => reviewService.listForProduct(productId, page, 10),
  });

  const eligibility = useQuery({
    queryKey: ["reviews", productId, "eligibility"],
    queryFn: () => reviewService.eligibility(productId),
    enabled: Boolean(user),
    retry: false,
  });

  function invalidate() {
    queryClient.invalidateQueries({ queryKey: ["reviews", productId] });
  }

  async function submitNew(input: ReviewInput) {
    try {
      await reviewService.create(productId, input);
      toast.success("Thanks! Your review was submitted and is awaiting moderation.");
      setEditing(false);
      invalidate();
    } catch (error) {
      // A 403 NOT_PURCHASED (or any API error) is surfaced as-is.
      toast.error(errorMessage(error));
    }
  }

  async function submitEdit(input: ReviewInput) {
    const existing = eligibility.data?.existing_review;
    if (!existing) return;
    try {
      await reviewService.update(existing.id, input);
      toast.success("Review updated — it will be moderated again before it appears publicly.");
      setEditing(false);
      invalidate();
    } catch (error) {
      toast.error(errorMessage(error));
    }
  }

  async function deleteMine() {
    const existing = eligibility.data?.existing_review;
    if (!existing) return;
    if (!window.confirm("Delete your review? This cannot be undone.")) return;
    try {
      await reviewService.remove(existing.id);
      toast.success("Your review was deleted.");
      invalidate();
    } catch (error) {
      toast.error(errorMessage(error));
    }
  }

  const summary = list.data?.summary;
  const myReview = eligibility.data?.existing_review ?? null;

  return (
    <div>
      {list.isPending ? (
        <ReviewsSkeleton />
      ) : list.isError ? (
        <p className="text-sm text-muted-foreground">
          Reviews could not be loaded right now.
        </p>
      ) : summary ? (
        <>
          <div className="flex flex-col gap-6 sm:flex-row sm:gap-10">
            <div>
              <p className="flex items-center gap-2">
                <span className="text-3xl font-semibold tabular-nums">
                  {summary.count > 0 ? summary.average.toFixed(1) : "—"}
                </span>
                <Stars rating={summary.average} />
              </p>
              <p className="mt-1 text-sm text-muted-foreground">
                {summary.count}{" "}
                {summary.count === 1 ? "review" : "reviews"}
              </p>
            </div>
            <div className="flex w-full max-w-xs flex-col gap-1.5">
              {([5, 4, 3, 2, 1] as const).map((star) => {
                const count =
                  summary.distribution[String(star) as "1" | "2" | "3" | "4" | "5"];
                const pct =
                  summary.count > 0 ? Math.round((count / summary.count) * 100) : 0;
                return (
                  <div key={star} className="flex items-center gap-2 text-xs">
                    <span className="w-6 tabular-nums">{star} ★</span>
                    <div
                      className="h-2 flex-1 rounded-full bg-muted"
                      role="img"
                      aria-label={`${count} reviews with ${star} stars (${pct}%)`}
                    >
                      <div
                        className="h-2 rounded-full bg-amber-400"
                        style={{ width: `${pct}%` }}
                      />
                    </div>
                    <span className="w-8 text-right tabular-nums text-muted-foreground">
                      {count}
                    </span>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="mt-4">
            {list.data.items.length === 0 ? (
              <p className="text-sm text-muted-foreground">
                No reviews yet for this product.
              </p>
            ) : (
              list.data.items.map((review) => (
                <ReviewCard key={review.id} review={review} />
              ))
            )}
            {list.data.pagination.total_pages > 1 && (
              <div className="mt-2 flex gap-2">
                <Button
                  variant="outline"
                  size="sm"
                  disabled={page <= 1}
                  onClick={() => setPage(page - 1)}
                >
                  Previous
                </Button>
                <Button
                  variant="outline"
                  size="sm"
                  disabled={page >= list.data.pagination.total_pages}
                  onClick={() => setPage(page + 1)}
                >
                  Next
                </Button>
              </div>
            )}
          </div>
        </>
      ) : null}

      <div className="mt-8 border-t border-border pt-6">
        {!user ? (
          <p className="text-sm text-muted-foreground">
            <Link href="/login" className="font-medium text-foreground hover:underline">
              Sign in
            </Link>{" "}
            to review this product — reviews are open to customers whose
            order has been delivered.
          </p>
        ) : eligibility.isPending ? (
          <Skeleton className="h-4 w-64" />
        ) : myReview ? (
          <div>
            <h3 className="font-semibold">Your review</h3>
            <p className="mt-1 text-sm text-muted-foreground">
              Status:{" "}
              <span className="font-medium capitalize">{myReview.status}</span>
              {myReview.status === "pending" &&
                " — it will appear publicly once approved."}
            </p>
            {editing ? (
              <div className="mt-3">
                <ReviewForm
                  initial={myReview}
                  onSubmit={submitEdit}
                  submitLabel="Save changes"
                />
                <Button
                  variant="ghost"
                  size="sm"
                  className="mt-2"
                  onClick={() => setEditing(false)}
                >
                  Cancel editing
                </Button>
              </div>
            ) : (
              <>
                <div className="mt-2">
                  <ReviewCard review={myReview} />
                </div>
                <div className="flex gap-2">
                  <Button variant="outline" size="sm" onClick={() => setEditing(true)}>
                    Edit review
                  </Button>
                  <Button variant="ghost" size="sm" onClick={deleteMine}>
                    Delete review
                  </Button>
                </div>
              </>
            )}
          </div>
        ) : eligibility.data?.can_review ? (
          <div>
            <h3 className="font-semibold">Write a review</h3>
            <div className="mt-3">
              <ReviewForm onSubmit={submitNew} submitLabel="Submit review" />
            </div>
          </div>
        ) : (
          <p className="text-sm text-muted-foreground">
            You can review this product after an order containing it has
            been delivered.
          </p>
        )}
      </div>
    </div>
  );
}
