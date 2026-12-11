import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";
import { notFound } from "next/navigation";

import { Container } from "@/components/shared/container";
import { APP_URL } from "@/constants";
import { ArticleBody } from "@/features/blog/components/article-body";
import { ArticleCard } from "@/features/blog/components/article-card";
import { ProductRail } from "@/features/blog/components/product-rail";
import { ShareButtons } from "@/features/blog/components/share-buttons";
import { formatBlogDate } from "@/features/blog/lib/render-article";
import { ApiError } from "@/lib/api-error";
import { blogService } from "@/services/blog.service";
import type { BlogPostDetail } from "@/types/blog";

async function fetchPost(slug: string): Promise<BlogPostDetail | null> {
  try {
    return await blogService.bySlug(slug);
  } catch (err) {
    if (err instanceof ApiError && err.status === 404) return null;
    throw err;
  }
}

export async function generateMetadata({
  params,
}: {
  params: Promise<{ slug: string }>;
}): Promise<Metadata> {
  const { slug } = await params;
  const post = await fetchPost(slug).catch(() => null);
  if (!post) return { title: "Article not found" };

  const title = post.seo.metaTitle || post.title;
  const description = post.seo.metaDescription || post.excerpt;
  const canonical = post.seo.canonicalUrl || `${APP_URL}/blog/${post.slug}`;
  const ogImage = post.seo.ogImage || post.featuredImage || undefined;

  return {
    title,
    description,
    keywords: post.seo.focusKeyword ? [post.seo.focusKeyword] : undefined,
    alternates: { canonical },
    robots: post.seo.noIndex ? { index: false, follow: true } : undefined,
    openGraph: {
      type: "article",
      title,
      description,
      url: canonical,
      images: ogImage ? [{ url: ogImage }] : undefined,
      publishedTime: post.publishedAt ?? undefined,
      modifiedTime: post.updatedAt,
      authors: [post.authorName],
      tags: post.tags.map((t) => t.name),
    },
    twitter: {
      card: "summary_large_image",
      title,
      description,
      images: ogImage ? [ogImage] : undefined,
    },
  };
}

export default async function BlogArticlePage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const post = await fetchPost(slug);
  if (!post) notFound();

  const canonical = post.seo.canonicalUrl || `${APP_URL}/blog/${post.slug}`;
  const updatedLater =
    post.updatedAt &&
    post.publishedAt &&
    new Date(post.updatedAt).getTime() - new Date(post.publishedAt).getTime() >
      24 * 60 * 60 * 1000;

  const blogPosting = {
    "@context": "https://schema.org",
    "@type": "BlogPosting",
    headline: post.title,
    description: post.seo.metaDescription || post.excerpt,
    image: post.seo.ogImage || post.featuredImage || undefined,
    author: { "@type": "Person", name: post.authorName },
    publisher: { "@type": "Organization", name: "Cartznz" },
    datePublished: post.publishedAt,
    dateModified: post.updatedAt,
    mainEntityOfPage: canonical,
  };
  const breadcrumb = {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: [
      { "@type": "ListItem", position: 1, name: "Home", item: APP_URL },
      { "@type": "ListItem", position: 2, name: "Blog", item: `${APP_URL}/blog` },
      { "@type": "ListItem", position: 3, name: post.title, item: canonical },
    ],
  };

  return (
    <Container className="py-8">
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(blogPosting) }}
      />
      <script
        type="application/ld+json"
        dangerouslySetInnerHTML={{ __html: JSON.stringify(breadcrumb) }}
      />

      <nav aria-label="Breadcrumb" className="mb-6 text-sm text-muted-foreground">
        <Link href="/" className="hover:underline">
          Home
        </Link>{" "}
        /{" "}
        <Link href="/blog" className="hover:underline">
          Blog
        </Link>{" "}
        / <span className="text-foreground">{post.title}</span>
      </nav>

      <article className="mx-auto max-w-3xl">
        {post.categories.length > 0 && (
          <div className="mb-3 flex flex-wrap gap-1.5">
            {post.categories.map((cat) => (
              <Link
                key={cat.id}
                href={`/blog/category/${cat.slug}`}
                className="rounded-full bg-secondary px-2.5 py-0.5 text-xs font-medium text-secondary-foreground hover:underline"
              >
                {cat.name}
              </Link>
            ))}
          </div>
        )}
        <h1 className="text-3xl font-bold leading-tight tracking-tight md:text-4xl">
          {post.title}
        </h1>
        <p className="mt-4 text-sm text-muted-foreground">
          By {post.authorName} · {formatBlogDate(post.publishedAt)} ·{" "}
          {post.readingTimeMinutes} min read
          {updatedLater && <> · Updated {formatBlogDate(post.updatedAt)}</>}
        </p>

        {post.featuredImage && (
          <span className="relative mt-6 block aspect-[16/9] w-full overflow-hidden rounded-2xl">
            <Image
              src={post.featuredImage}
              alt={post.title}
              fill
              priority
              sizes="(max-width: 767px) 100vw, 768px"
              className="object-cover"
            />
          </span>
        )}

        <div className="mt-8">
          <ArticleBody contentHtml={post.contentHtml} />
        </div>

        <ProductRail products={post.relatedProducts} />

        {post.tags.length > 0 && (
          <div className="mt-8 flex flex-wrap gap-2">
            {post.tags.map((tag) => (
              <Link
                key={tag.id}
                href={`/blog/tag/${tag.slug}`}
                className="rounded-full bg-secondary px-3 py-1 text-sm text-secondary-foreground hover:underline"
              >
                #{tag.name}
              </Link>
            ))}
          </div>
        )}

        <div className="mt-8 border-t border-border pt-6">
          <ShareButtons url={canonical} title={post.title} />
        </div>

        {(post.previous || post.next) && (
          <nav
            aria-label="More articles"
            className="mt-10 grid gap-3 border-t border-border pt-6 sm:grid-cols-2"
          >
            {post.previous ? (
              <Link
                href={`/blog/${post.previous.slug}`}
                className="rounded-xl border border-border p-4 hover:shadow-md"
              >
                <span className="text-xs text-muted-foreground">← Previous article</span>
                <span className="mt-1 block font-medium leading-snug">
                  {post.previous.title}
                </span>
              </Link>
            ) : (
              <span />
            )}
            {post.next && (
              <Link
                href={`/blog/${post.next.slug}`}
                className="rounded-xl border border-border p-4 text-right hover:shadow-md"
              >
                <span className="text-xs text-muted-foreground">Next article →</span>
                <span className="mt-1 block font-medium leading-snug">
                  {post.next.title}
                </span>
              </Link>
            )}
          </nav>
        )}
      </article>

      {post.relatedPosts.length > 0 && (
        <section aria-label="Related articles" className="mx-auto mt-14 max-w-5xl">
          <h2 className="mb-4 text-xl font-semibold">Related articles</h2>
          <div className="grid gap-5 sm:grid-cols-2 lg:grid-cols-4">
            {post.relatedPosts.map((related) => (
              <ArticleCard key={related.id} post={related} />
            ))}
          </div>
        </section>
      )}
    </Container>
  );
}
