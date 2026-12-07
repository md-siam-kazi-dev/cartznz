"use client";

import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ArticleCard } from "@/features/blog/components/article-card";
import { blogService } from "@/services/blog.service";
import type { BlogListParams, BlogPostSummary } from "@/types/blog";

/**
 * Client-side continuation of a server-rendered first page:
 * "Load more" fetches the next page through the blog Server
 * Action and appends its cards to the grid.
 */
export function LoadMoreArticles({
  initial,
  totalPages,
  params,
}: {
  initial: BlogPostSummary[];
  totalPages: number;
  params: BlogListParams;
}) {
  const [posts, setPosts] = useState(initial);
  const [page, setPage] = useState(1);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const hasMore = page < totalPages;

  async function loadMore() {
    setLoading(true);
    setError(null);
    try {
      const next = await blogService.list({ ...params, page: page + 1 });
      setPosts((prev) => [...prev, ...next.items]);
      setPage((p) => p + 1);
    } catch {
      setError("Could not load more articles — please try again.");
    } finally {
      setLoading(false);
    }
  }

  return (
    <div>
      <div className="grid gap-5 sm:grid-cols-2 lg:grid-cols-3">
        {posts.map((post) => (
          <ArticleCard key={post.id} post={post} />
        ))}
      </div>
      {error && <p className="mt-4 text-center text-sm text-destructive">{error}</p>}
      {hasMore && (
        <div className="mt-8 text-center">
          <Button onClick={loadMore} disabled={loading} variant="outline">
            {loading ? "Loading…" : "Load more articles"}
          </Button>
        </div>
      )}
    </div>
  );
}
