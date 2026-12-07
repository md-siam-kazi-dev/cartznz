import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";

import { Container } from "@/components/shared/container";
import { ArticleBody } from "@/features/blog/components/article-body";
import { formatBlogDate } from "@/features/blog/lib/render-article";
import { blogService } from "@/services/blog.service";

export const metadata: Metadata = {
  title: "Article preview | Cartznz",
  robots: { index: false, follow: false },
};

/**
 * Draft preview: renders any article (draft or scheduled included)
 * exactly as the public page will, but the data comes from the
 * ADMIN endpoint — the backend only answers it for a signed-in
 * admin, everyone else gets a 404 here. Not linked publicly and
 * noindexed.
 */
export default async function BlogPreviewPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  const post = await blogService.adminGet(id).catch(() => null);
  if (!post) notFound();

  const [categories, tags] = await Promise.all([
    blogService.adminCategories().catch(() => []),
    blogService.adminTags().catch(() => []),
  ]);
  const categoryNames = categories
    .filter((c) => post.categoryIds.includes(c.id))
    .map((c) => c.name);
  const tagNames = tags
    .filter((t) => post.tagIds.includes(t.id))
    .map((t) => t.name);

  return (
    <Container className="py-8">
      <div className="mb-6 rounded-xl border border-amber-300 bg-amber-50 p-4 text-sm text-amber-900 dark:border-amber-700 dark:bg-amber-950 dark:text-amber-100">
        <strong>Preview — {post.status}.</strong> Only you can see this page.
        {post.status !== "published" && (
          <>
            {" "}
            Publish it from the{" "}
            <Link href={`/admin/blog/edit/${post.id}`} className="underline">
              editor
            </Link>{" "}
            when it looks right.
          </>
        )}
      </div>

      <article className="mx-auto max-w-3xl">
        {categoryNames.length > 0 && (
          <div className="mb-3 flex flex-wrap gap-1.5">
            {categoryNames.map((name) => (
              <span
                key={name}
                className="rounded-full bg-secondary px-2.5 py-0.5 text-xs font-medium text-secondary-foreground"
              >
                {name}
              </span>
            ))}
          </div>
        )}
        <h1 className="text-3xl font-bold leading-tight tracking-tight md:text-4xl">
          {post.title}
        </h1>
        <p className="mt-4 text-sm text-muted-foreground">
          By {post.authorName} ·{" "}
          {formatBlogDate(post.publishedAt ?? post.scheduledAt ?? post.createdAt)} ·{" "}
          {post.readingTimeMinutes} min read
        </p>
        {post.featuredImage && (
          // eslint-disable-next-line @next/next/no-img-element
          <img
            src={post.featuredImage}
            alt={post.title}
            className="mt-6 aspect-[16/9] w-full rounded-2xl object-cover"
          />
        )}
        <div className="mt-8">
          <ArticleBody contentHtml={post.contentHtml} />
        </div>
        {tagNames.length > 0 && (
          <div className="mt-8 flex flex-wrap gap-2">
            {tagNames.map((name) => (
              <span
                key={name}
                className="rounded-full bg-secondary px-3 py-1 text-sm text-secondary-foreground"
              >
                #{name}
              </span>
            ))}
          </div>
        )}
      </article>
    </Container>
  );
}
