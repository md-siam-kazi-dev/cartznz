import Link from "next/link";

import { formatBlogDate } from "@/features/blog/lib/render-article";
import type { BlogPostSummary } from "@/types/blog";

/**
 * One article card — used by the blog homepage, category/tag
 * archives, search results and related-articles rails. Plain
 * component (no hooks) so both server pages and the client-side
 * Load More list can render it.
 */
export function ArticleCard({ post }: { post: BlogPostSummary }) {
  return (
    <article className="group flex flex-col overflow-hidden rounded-2xl border border-border bg-card transition-shadow hover:shadow-md">
      <Link
        href={`/blog/${post.slug}`}
        className="block"
        aria-label={`Read: ${post.title}`}
      >
        {post.featuredImage ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img
            src={post.featuredImage}
            alt=""
            loading="lazy"
            className="aspect-[16/9] w-full object-cover"
          />
        ) : (
          <div className="flex aspect-[16/9] w-full items-center justify-center bg-muted text-3xl font-bold text-muted-foreground">
            {post.title.charAt(0)}
          </div>
        )}
      </Link>
      <div className="flex flex-1 flex-col gap-2 p-4">
        {post.categories.length > 0 && (
          <div className="flex flex-wrap gap-1.5">
            {post.categories.map((cat) => (
              <Link
                key={cat.id}
                href={`/blog/category/${cat.slug}`}
                className="rounded-full bg-secondary px-2 py-0.5 text-xs font-medium text-secondary-foreground hover:underline"
              >
                {cat.name}
              </Link>
            ))}
          </div>
        )}
        <Link href={`/blog/${post.slug}`} className="block">
          <h3 className="line-clamp-2 text-base font-semibold leading-snug group-hover:underline">
            {post.title}
          </h3>
        </Link>
        <p className="line-clamp-2 text-sm text-muted-foreground">{post.excerpt}</p>
        <p className="mt-auto pt-1 text-xs text-muted-foreground">
          {post.authorName} · {formatBlogDate(post.publishedAt)} ·{" "}
          {post.readingTimeMinutes} min read
        </p>
      </div>
    </article>
  );
}
