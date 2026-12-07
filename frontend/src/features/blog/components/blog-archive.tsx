import { Container } from "@/components/shared/container";
import { LoadMoreArticles } from "@/features/blog/components/load-more";
import { blogService } from "@/services/blog.service";
import type { BlogListParams } from "@/types/blog";

const PAGE_SIZE = 12;

/**
 * Shared archive body for category, tag and search pages: a
 * heading, an optional description, and the paginated article
 * grid (server-rendered first page + client Load More).
 */
export async function BlogArchive({
  title,
  description,
  params,
  emptyMessage,
}: {
  title: string;
  description?: string;
  params: BlogListParams;
  emptyMessage: string;
}) {
  const first = await blogService
    .list({ ...params, limit: PAGE_SIZE })
    .catch(() => null);

  return (
    <Container className="py-8">
      <header className="mb-8">
        <h1 className="text-3xl font-bold tracking-tight">{title}</h1>
        {description && <p className="mt-2 max-w-2xl text-muted-foreground">{description}</p>}
      </header>
      {first && first.items.length > 0 ? (
        <LoadMoreArticles
          initial={first.items}
          totalPages={first.pagination.total_pages}
          params={{ ...params, limit: PAGE_SIZE }}
        />
      ) : (
        <div className="rounded-2xl border border-dashed border-border p-10 text-center">
          <p className="text-muted-foreground">{emptyMessage}</p>
        </div>
      )}
    </Container>
  );
}
