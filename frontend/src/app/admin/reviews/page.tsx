"use client";

import { useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { BadgeCheck, Star } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/shared/empty-state";
import { ReviewListSkeleton } from "@/components/skeletons/admin-skeletons";
import { Button } from "@/components/ui/button";
import { Pagination } from "@/components/admin/pagination";
import { ReviewStatusBadge } from "@/components/admin/status-badge";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { reviewService } from "@/services/review.service";
import type { Review } from "@/types/admin";
import { cn } from "@/lib/utils";

const TABS = [
  { value: "pending", label: "Pending" },
  { value: "approved", label: "Approved" },
  { value: "rejected", label: "Rejected" },
  { value: "hidden", label: "Hidden" },
  { value: "", label: "All" },
] as const;

function Stars({ rating }: { rating: number }) {
  return (
    <span
      className="inline-flex items-center gap-0.5"
      role="img"
      aria-label={`Rated ${rating} out of 5`}
    >
      {[1, 2, 3, 4, 5].map((star) => (
        <Star
          key={star}
          className={cn(
            "size-3.5",
            star <= rating
              ? "fill-amber-400 text-amber-400"
              : "fill-muted text-muted-foreground/40",
          )}
        />
      ))}
    </span>
  );
}

function ReviewCard({ review }: { review: Review }) {
  const queryClient = useQueryClient();
  const [replyDraft, setReplyDraft] = useState(review.admin_response?.message ?? "");
  const [busy, setBusy] = useState(false);

  function invalidate() {
    queryClient.invalidateQueries({ queryKey: ["admin", "reviews"] });
  }

  async function moderate(status: "approved" | "rejected" | "hidden") {
    setBusy(true);
    try {
      await reviewService.adminSetStatus(review.id, status);
      toast.success(`Review ${status}`);
      invalidate();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setBusy(false);
    }
  }

  async function saveReply() {
    if (replyDraft.trim() === "") {
      toast.error("Write a reply first.");
      return;
    }
    setBusy(true);
    try {
      if (review.admin_response) {
        await reviewService.adminUpdateReply(review.id, replyDraft.trim());
      } else {
        await reviewService.adminReply(review.id, replyDraft.trim());
      }
      toast.success("Store reply saved");
      invalidate();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setBusy(false);
    }
  }

  async function deleteReply() {
    if (!window.confirm("Remove the store reply from this review?")) return;
    setBusy(true);
    try {
      await reviewService.adminDeleteReply(review.id);
      toast.success("Store reply removed");
      setReplyDraft("");
      invalidate();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setBusy(false);
    }
  }

  return (
    <article className="rounded-xl border border-border bg-card px-5 py-4">
      <div className="flex flex-wrap items-center gap-2">
        <Stars rating={review.rating} />
        <span className="text-sm font-medium">{review.user_name || "Customer"}</span>
        {review.is_verified_purchase && (
          <span className="inline-flex items-center gap-1 text-xs font-medium text-green-800">
            <BadgeCheck className="size-3.5" /> Verified purchase
          </span>
        )}
        <ReviewStatusBadge status={review.status} />
        <span className="ml-auto text-xs text-muted-foreground tabular-nums">
          {new Date(review.created_at).toLocaleString()}
        </span>
      </div>

      {review.title && (
        <h3 className="mt-2 text-sm font-semibold">{review.title}</h3>
      )}
      <p className="mt-1 whitespace-pre-line text-sm">{review.comment}</p>
      <p className="mt-2 text-xs text-muted-foreground tabular-nums">
        Product ID {review.product_id}
      </p>

      <div className="mt-4 border-t border-border pt-4">
        <label
          htmlFor={`reply-${review.id}`}
          className="text-xs font-medium uppercase tracking-wide text-muted-foreground"
        >
          Store reply
        </label>
        <textarea
          id={`reply-${review.id}`}
          value={replyDraft}
          onChange={(e) => setReplyDraft(e.target.value)}
          rows={2}
          maxLength={2000}
          placeholder="Reply publicly as the store…"
          className="mt-1.5 w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
        />
        <div className="mt-2 flex flex-wrap gap-2">
          <Button size="sm" onClick={saveReply} disabled={busy}>
            {review.admin_response ? "Update reply" : "Post reply"}
          </Button>
          {review.admin_response && (
            <Button
              size="sm"
              variant="ghost"
              onClick={deleteReply}
              disabled={busy}
            >
              Remove reply
            </Button>
          )}
        </div>
        {review.admin_response && (
          <p className="mt-2 text-xs text-muted-foreground">
            Current reply posted{" "}
            {new Date(review.admin_response.responded_at).toLocaleString()} —
            shown on the product page as an official store response.
          </p>
        )}
      </div>

      <div className="mt-4 flex flex-wrap gap-2 border-t border-border pt-4">
        {review.status !== "approved" && (
          <Button size="sm" onClick={() => moderate("approved")} disabled={busy}>
            Approve
          </Button>
        )}
        {review.status !== "rejected" && (
          <Button
            size="sm"
            variant="outline"
            onClick={() => moderate("rejected")}
            disabled={busy}
          >
            Reject
          </Button>
        )}
        {review.status !== "hidden" && (
          <Button
            size="sm"
            variant="ghost"
            onClick={() => moderate("hidden")}
            disabled={busy}
          >
            Hide
          </Button>
        )}
      </div>
    </article>
  );
}

export default function AdminReviewsPage() {
  const [tab, setTab] = useState<string>("pending");
  const [page, setPage] = useState(1);

  const reviews = useQuery({
    queryKey: ["admin", "reviews", { tab, page }],
    queryFn: () =>
      reviewService.adminList({
        status: tab || undefined,
        page,
        limit: 10,
      }),
  });

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-2xl font-semibold tracking-tight">Reviews</h1>

      <div
        className="flex flex-wrap gap-1 rounded-md border border-border p-1 self-start"
        role="tablist"
        aria-label="Review status filter"
      >
        {TABS.map((t) => (
          <button
            key={t.label}
            role="tab"
            aria-selected={tab === t.value}
            onClick={() => {
              setTab(t.value);
              setPage(1);
            }}
            className={cn(
              "rounded px-3 py-1.5 text-sm",
              tab === t.value
                ? "bg-primary font-medium text-primary-foreground"
                : "text-muted-foreground hover:text-foreground",
            )}
          >
            {t.label}
          </button>
        ))}
      </div>

      {reviews.isPending ? (
        <ReviewListSkeleton rows={3} />
      ) : reviews.isError ? (
        <EmptyState
          title="Could not load reviews"
          description={adminErrorMessage(reviews.error)}
        />
      ) : reviews.data.items.length === 0 ? (
        <EmptyState
          title="No reviews in this queue"
          description={
            tab === "pending"
              ? "New customer reviews will appear here for moderation."
              : "No reviews match this filter."
          }
        />
      ) : (
        <>
          <div className="flex flex-col gap-4">
            {reviews.data.items.map((review) => (
              <ReviewCard key={review.id} review={review} />
            ))}
          </div>
          <Pagination meta={reviews.data.pagination} onPage={setPage} />
        </>
      )}
    </div>
  );
}
