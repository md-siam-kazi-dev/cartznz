"use client";

import { useState } from "react";
import Link from "next/link";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Plus } from "lucide-react";
import { toast } from "sonner";

import {
  AdminCard,
  AdminCardActions,
  AdminCardHeader,
  AdminCardRow,
  MobileCardList,
} from "@/components/admin/responsive-cards";
import { EmptyState } from "@/components/shared/empty-state";
import { TableSkeleton } from "@/components/skeletons/admin-skeletons";
import { Button } from "@/components/ui/button";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { formatBlogDate } from "@/features/blog/lib/render-article";
import { blogService } from "@/services/blog.service";
import { cn } from "@/lib/utils";

const STATUS_STYLES: Record<string, string> = {
  published: "bg-green-100 text-green-800",
  draft: "bg-gray-100 text-gray-700",
  scheduled: "bg-blue-100 text-blue-800",
};

const PAGE_SIZE = 20;

export default function AdminBlogPage() {
  const queryClient = useQueryClient();
  const [search, setSearch] = useState("");
  const [status, setStatus] = useState("");
  const [page, setPage] = useState(1);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);

  const statsQuery = useQuery({
    queryKey: ["admin", "blog", "stats"],
    queryFn: () => blogService.adminStats(),
  });
  const postsQuery = useQuery({
    queryKey: ["admin", "blog", "posts", { search, status, page }],
    queryFn: () =>
      blogService.adminList({
        q: search.trim() || undefined,
        status: status || undefined,
        page,
        limit: PAGE_SIZE,
      }),
  });

  const invalidate = () => {
    void queryClient.invalidateQueries({ queryKey: ["admin", "blog"] });
  };

  async function runAction(action: () => Promise<unknown>, message: string) {
    try {
      await action();
      toast.success(message);
      invalidate();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    }
  }

  const stats = statsQuery.data;
  const posts = postsQuery.data?.items ?? [];
  const totalPages = postsQuery.data?.pagination.total_pages ?? 1;

  return (
    <div className="space-y-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h1 className="text-2xl font-bold tracking-tight">Blog posts</h1>
          <p className="text-sm text-muted-foreground">
            Write buying guides and articles that bring shoppers in from
            Google.
          </p>
        </div>
        <Button asChild>
          <Link href="/admin/blog/create">
            <Plus className="mr-1 h-4 w-4" /> New article
          </Link>
        </Button>
      </div>

      {stats && (
        <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
          {[
            ["Total articles", stats.total],
            ["Published", stats.published],
            ["Drafts", stats.drafts],
            ["Scheduled", stats.scheduled],
          ].map(([label, value]) => (
            <div key={label} className="rounded-xl border border-border bg-card p-4">
              <p className="text-2xl font-bold">{value}</p>
              <p className="text-sm text-muted-foreground">{label}</p>
            </div>
          ))}
        </div>
      )}

      <div className="flex flex-wrap gap-2">
        <input
          value={search}
          onChange={(e) => {
            setSearch(e.target.value);
            setPage(1);
          }}
          placeholder="Search articles…"
          className="h-9 w-full max-w-xs rounded-md border border-input bg-background px-3 text-sm"
        />
        <select
          value={status}
          onChange={(e) => {
            setStatus(e.target.value);
            setPage(1);
          }}
          aria-label="Filter by status"
          className="h-9 rounded-md border border-input bg-background px-2 text-sm"
        >
          <option value="">All statuses</option>
          <option value="published">Published</option>
          <option value="draft">Draft</option>
          <option value="scheduled">Scheduled</option>
        </select>
      </div>

      {postsQuery.isLoading ? (
        <TableSkeleton />
      ) : posts.length === 0 ? (
        <EmptyState
          title="No articles found"
          description="Create your first article, or adjust the search and filters."
        />
      ) : (
        <>
        <MobileCardList>
          {posts.map((post) => (
            <AdminCard key={post.id}>
              <AdminCardHeader
                title={
                  <span className="block min-w-0">
                    <span className="block truncate">{post.title}</span>
                    <span className="block truncate text-xs font-normal text-muted-foreground">
                      /blog/{post.slug} · {post.viewCount} reads · updated{" "}
                      {formatBlogDate(post.updatedAt)}
                    </span>
                  </span>
                }
                badge={
                  <span
                    className={cn(
                      "inline-flex rounded-full px-2 py-0.5 text-xs font-medium capitalize",
                      STATUS_STYLES[post.status] ?? STATUS_STYLES.draft,
                    )}
                  >
                    {post.status}
                  </span>
                }
              />
              <AdminCardRow label="Author">{post.authorName}</AdminCardRow>
              <AdminCardRow label="Published">
                {post.publishedAt ? formatBlogDate(post.publishedAt) : "—"}
              </AdminCardRow>
              <AdminCardActions>
                <Button asChild size="sm" variant="outline">
                  <Link href={`/admin/blog/edit/${post.id}`}>Edit</Link>
                </Button>
                {post.status === "published" ? (
                  <>
                    <Button asChild size="sm" variant="ghost">
                      <Link href={`/blog/${post.slug}`} target="_blank">
                        View
                      </Link>
                    </Button>
                    <Button
                      size="sm"
                      variant="ghost"
                      onClick={() =>
                        void runAction(
                          () => blogService.adminUnpublish(post.id),
                          "Article unpublished — it is a draft again.",
                        )
                      }
                    >
                      Unpublish
                    </Button>
                  </>
                ) : (
                  <>
                    <Button asChild size="sm" variant="ghost">
                      <Link href={`/blog/preview/${post.id}`} target="_blank">
                        Preview
                      </Link>
                    </Button>
                    <Button
                      size="sm"
                      variant="ghost"
                      onClick={() =>
                        void runAction(
                          () => blogService.adminPublish(post.id),
                          "Article published.",
                        )
                      }
                    >
                      Publish
                    </Button>
                  </>
                )}
                {confirmDeleteId === post.id ? (
                  <Button
                    size="sm"
                    variant="destructive"
                    onClick={() =>
                      void runAction(async () => {
                        await blogService.adminDelete(post.id);
                        setConfirmDeleteId(null);
                      }, "Article deleted.")
                    }
                  >
                    Confirm delete
                  </Button>
                ) : (
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => setConfirmDeleteId(post.id)}
                  >
                    Delete
                  </Button>
                )}
              </AdminCardActions>
            </AdminCard>
          ))}
        </MobileCardList>

        <div className="hidden overflow-x-auto rounded-xl border border-border bg-card md:block">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-border text-left text-muted-foreground">
                <th className="px-4 py-3 font-medium">Article</th>
                <th className="px-4 py-3 font-medium">Status</th>
                <th className="px-4 py-3 font-medium">Author</th>
                <th className="px-4 py-3 font-medium">Published</th>
                <th className="px-4 py-3 font-medium">Reads</th>
                <th className="px-4 py-3 font-medium">Updated</th>
                <th className="px-4 py-3 font-medium">Actions</th>
              </tr>
            </thead>
            <tbody>
              {posts.map((post) => (
                <tr key={post.id} className="border-b border-border last:border-0">
                  <td className="max-w-xs px-4 py-3">
                    <Link
                      href={`/admin/blog/edit/${post.id}`}
                      className="block truncate font-medium hover:underline"
                    >
                      {post.title}
                    </Link>
                    <span className="block truncate text-xs text-muted-foreground">
                      /blog/{post.slug}
                    </span>
                  </td>
                  <td className="px-4 py-3">
                    <span
                      className={cn(
                        "inline-flex rounded-full px-2 py-0.5 text-xs font-medium capitalize",
                        STATUS_STYLES[post.status] ?? STATUS_STYLES.draft,
                      )}
                    >
                      {post.status}
                    </span>
                  </td>
                  <td className="px-4 py-3">{post.authorName}</td>
                  <td className="px-4 py-3">
                    {post.publishedAt ? formatBlogDate(post.publishedAt) : "—"}
                  </td>
                  <td className="px-4 py-3">{post.viewCount}</td>
                  <td className="px-4 py-3">{formatBlogDate(post.updatedAt)}</td>
                  <td className="px-4 py-3">
                    <div className="flex flex-wrap gap-1">
                      <Button asChild size="sm" variant="outline">
                        <Link href={`/admin/blog/edit/${post.id}`}>Edit</Link>
                      </Button>
                      {post.status === "published" ? (
                        <>
                          <Button asChild size="sm" variant="ghost">
                            <Link href={`/blog/${post.slug}`} target="_blank">
                              View
                            </Link>
                          </Button>
                          <Button
                            size="sm"
                            variant="ghost"
                            onClick={() =>
                              void runAction(
                                () => blogService.adminUnpublish(post.id),
                                "Article unpublished — it is a draft again.",
                              )
                            }
                          >
                            Unpublish
                          </Button>
                        </>
                      ) : (
                        <>
                          <Button asChild size="sm" variant="ghost">
                            <Link href={`/blog/preview/${post.id}`} target="_blank">
                              Preview
                            </Link>
                          </Button>
                          <Button
                            size="sm"
                            variant="ghost"
                            onClick={() =>
                              void runAction(
                                () => blogService.adminPublish(post.id),
                                "Article published.",
                              )
                            }
                          >
                            Publish
                          </Button>
                        </>
                      )}
                      {confirmDeleteId === post.id ? (
                        <Button
                          size="sm"
                          variant="destructive"
                          onClick={() =>
                            void runAction(async () => {
                              await blogService.adminDelete(post.id);
                              setConfirmDeleteId(null);
                            }, "Article deleted.")
                          }
                        >
                          Confirm delete
                        </Button>
                      ) : (
                        <Button
                          size="sm"
                          variant="ghost"
                          onClick={() => setConfirmDeleteId(post.id)}
                        >
                          Delete
                        </Button>
                      )}
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        </>
      )}

      {totalPages > 1 && (
        <div className="flex items-center justify-center gap-3">
          <Button
            variant="outline"
            size="sm"
            disabled={page <= 1}
            onClick={() => setPage((p) => p - 1)}
          >
            Previous
          </Button>
          <span className="text-sm text-muted-foreground">
            Page {page} of {totalPages}
          </span>
          <Button
            variant="outline"
            size="sm"
            disabled={page >= totalPages}
            onClick={() => setPage((p) => p + 1)}
          >
            Next
          </Button>
        </div>
      )}

      {stats && stats.mostViewed.length > 0 && (
        <div className="rounded-xl border border-border bg-card p-4">
          <p className="mb-2 text-sm font-semibold">Most viewed</p>
          <ul className="space-y-1 text-sm">
            {stats.mostViewed.map((post) => (
              <li key={post.id} className="flex justify-between gap-3">
                <Link
                  href={`/admin/blog/edit/${post.id}`}
                  className="truncate hover:underline"
                >
                  {post.title}
                </Link>
                <span className="shrink-0 text-muted-foreground">
                  {post.viewCount} reads
                </span>
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  );
}
