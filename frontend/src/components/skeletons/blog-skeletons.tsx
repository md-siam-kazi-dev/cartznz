import { Skeleton } from "@/components/ui/skeleton";

/**
 * Blog skeletons. Each one mirrors the geometry of the real component
 * it stands in for — same max-widths, same image aspect ratio, same
 * paddings — so the page does not shift when the data arrives. Built
 * only from the shared Skeleton primitive.
 */

/** Mirrors ArticleCard: 16/9 cover, category chip, two-line title,
 *  two-line excerpt, meta pinned to the bottom. */
export function ArticleCardSkeleton() {
  return (
    <div className="flex flex-col overflow-hidden rounded-2xl border border-border bg-card">
      <Skeleton className="aspect-[16/9] w-full rounded-none" />
      <div className="flex flex-1 flex-col gap-2 p-4">
        <Skeleton className="h-5 w-20 rounded-full" />
        <Skeleton className="h-5 w-full" />
        <Skeleton className="h-5 w-2/3" />
        <Skeleton className="h-4 w-full" />
        <Skeleton className="h-4 w-5/6" />
        <Skeleton className="mt-auto h-3 w-1/2 pt-1" />
      </div>
    </div>
  );
}

export function BlogGridSkeleton({ count = 6 }: { count?: number }) {
  return (
    <div
      role="status"
      aria-label="Loading articles"
      className="grid gap-5 sm:grid-cols-2 lg:grid-cols-3"
    >
      <span className="sr-only">Loading articles…</span>
      {Array.from({ length: count }, (_, i) => (
        <ArticleCardSkeleton key={i} />
      ))}
    </div>
  );
}

function ParagraphLines({ lines }: { lines: string[] }) {
  return (
    <div className="space-y-2.5">
      {lines.map((width, i) => (
        <Skeleton key={i} className={`h-4 ${width}`} />
      ))}
    </div>
  );
}

/**
 * Mirrors the article page (blog/[slug]): breadcrumb, centered
 * max-w-3xl column with category chips, title, meta line, 16/9 cover,
 * body copy with section headings, tag pills, share row and
 * prev/next cards, then the wider related-articles rail.
 */
export function BlogArticleSkeleton() {
  return (
    <div role="status" aria-label="Loading article">
      <span className="sr-only">Loading article…</span>

      {/* Breadcrumb */}
      <Skeleton className="mb-6 h-4 w-72 max-w-full" />

      <div className="mx-auto max-w-3xl">
        {/* Category chips */}
        <div className="mb-3 flex flex-wrap gap-1.5">
          <Skeleton className="h-6 w-24 rounded-full" />
        </div>

        {/* Title — text-3xl, md:text-4xl */}
        <div className="space-y-2">
          <Skeleton className="h-9 w-full md:h-10" />
          <Skeleton className="h-9 w-11/12 md:h-10" />
          <Skeleton className="h-9 w-3/5 md:h-10" />
        </div>

        {/* Author · date · reading time */}
        <Skeleton className="mt-4 h-4 w-64 max-w-full" />

        {/* Featured image */}
        <Skeleton className="mt-6 aspect-[16/9] w-full rounded-2xl" />

        {/* Body */}
        <div className="mt-8">
          <ParagraphLines lines={["w-full", "w-full", "w-11/12", "w-4/5"]} />
          <Skeleton className="mb-4 mt-10 h-7 w-1/2" />
          <ParagraphLines
            lines={["w-full", "w-full", "w-10/12", "w-full", "w-3/5"]}
          />
          <Skeleton className="mb-4 mt-10 h-7 w-2/5" />
          <ParagraphLines lines={["w-full", "w-11/12", "w-full", "w-2/3"]} />
        </div>

        {/* Tags */}
        <div className="mt-8 flex flex-wrap gap-2">
          <Skeleton className="h-8 w-28 rounded-full" />
          <Skeleton className="h-8 w-36 rounded-full" />
          <Skeleton className="h-8 w-24 rounded-full" />
        </div>

        {/* Share row */}
        <div className="mt-8 flex flex-wrap items-center gap-2 border-t border-border pt-6">
          <Skeleton className="h-4 w-12" />
          <Skeleton className="h-9 w-20 rounded-full" />
          <Skeleton className="h-9 w-24 rounded-full" />
          <Skeleton className="h-9 w-28 rounded-full" />
        </div>

        {/* Previous / next */}
        <div className="mt-10 grid gap-3 border-t border-border pt-6 sm:grid-cols-2">
          {Array.from({ length: 2 }).map((_, i) => (
            <div key={i} className="rounded-xl border border-border p-4">
              <Skeleton className="h-3 w-28" />
              <Skeleton className="mt-2 h-5 w-3/4" />
              <Skeleton className="mt-1.5 h-5 w-1/2" />
            </div>
          ))}
        </div>
      </div>

      {/* Related articles */}
      <div className="mx-auto mt-14 max-w-5xl">
        <Skeleton className="mb-4 h-7 w-48" />
        <div className="grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
          {Array.from({ length: 4 }).map((_, i) => (
            <ArticleCardSkeleton key={i} />
          ))}
        </div>
      </div>
    </div>
  );
}
