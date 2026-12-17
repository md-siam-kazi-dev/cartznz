import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";

import { Container } from "@/components/shared/container";
import { Reveal } from "@/components/shared/reveal";
import { LoadMoreArticles } from "@/features/blog/components/load-more";
import { formatBlogDate } from "@/features/blog/lib/render-article";
import {
  getBlogCategories,
  getBlogPosts,
  getBlogTags,
} from "@/server/public-data";
import type { BlogCategory, BlogPostSummary, BlogTag } from "@/types/blog";
import type { Paginated } from "@/types/api";

export const metadata: Metadata = {
  title: "Blog — Guides, Tips & Insights",
  description:
    "Guides, tips and insights from Cartznz across many topics — trading, productivity, buying guides and more, written to help you learn and choose well.",
  alternates: { canonical: "/blog" },
  openGraph: {
    title: "Blog — Guides, Tips & Insights | Cartznz",
    description:
      "Guides, tips and insights from Cartznz across many topics — trading, productivity, buying guides and more.",
    url: "/blog",
    type: "website",
  },
};

const PAGE_SIZE = 9;

async function fetchBlogHome() {
  const [featured, latest, popular, categories, tags] = await Promise.all([
    getBlogPosts({ featured: true, limit: 1 }).catch(() => null),
    getBlogPosts({ limit: PAGE_SIZE }).catch(
      () => null,
    ) as Promise<Paginated<BlogPostSummary> | null>,
    getBlogPosts({ sort: "popular", limit: 5 }).catch(() => null),
    getBlogCategories().catch(() => [] as BlogCategory[]),
    getBlogTags().catch(() => [] as BlogTag[]),
  ]);
  return { featured, latest, popular, categories, tags };
}

export default async function BlogHomePage() {
  const { featured, latest, popular, categories, tags } = await fetchBlogHome();
  const hero = featured?.items[0] ?? null;
  const latestItems = (latest?.items ?? []).filter((p) => p.id !== hero?.id);
  const totalPages = latest?.pagination.total_pages ?? 1;
  const popularItems = popular?.items ?? [];
  const isEmpty = !hero && latestItems.length === 0;

  return (
    <Container className="py-8">
      <Reveal immediate>
      <header className="mb-8 max-w-2xl">
        <h1 className="text-3xl font-bold tracking-tight">The Cartznz Blog</h1>
        <p className="mt-2 text-muted-foreground">
          Guides, tips and insights across many topics — trading,
          productivity, buying guides and more, written to help you learn
          and choose well.
        </p>
        <form action="/blog/search" method="get" className="mt-4 flex gap-2" role="search">
          <input
            type="search"
            name="q"
            placeholder="Search articles…"
            aria-label="Search articles"
            className="h-10 w-full max-w-md rounded-md border border-input bg-background px-3 text-sm"
          />
          <button
            type="submit"
            className="h-10 shrink-0 rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground hover:bg-primary/90"
          >
            Search
          </button>
        </form>
      </header>
      </Reveal>

      {categories.length > 0 && (
        <nav aria-label="Blog categories" className="mb-8 flex flex-wrap gap-2">
          {categories.map((cat) => (
            <Link
              key={cat.id}
              href={`/blog/category/${cat.slug}`}
              className="rounded-full border border-border px-3 py-1 text-sm hover:bg-accent"
            >
              {cat.name}
              <span className="ml-1 text-muted-foreground">({cat.postCount})</span>
            </Link>
          ))}
        </nav>
      )}

      {isEmpty && (
        <div className="rounded-2xl border border-dashed border-border p-10 text-center">
          <p className="text-lg font-medium">No articles yet</p>
          <p className="mt-1 text-sm text-muted-foreground">
            Our first buying guides are on the way — check back soon.
          </p>
        </div>
      )}

      {hero && (
        <Reveal>
        <section aria-label="Featured article" className="mb-12">
          <article className="group grid overflow-hidden rounded-2xl border border-border bg-card md:grid-cols-2">
            <Link
              href={`/blog/${hero.slug}`}
              className="relative block min-h-56"
              aria-label={`Read: ${hero.title}`}
            >
              {hero.featuredImage ? (
                <Image
                  src={hero.featuredImage}
                  alt=""
                  fill
                  priority
                  sizes="(max-width: 767px) 100vw, 50vw"
                  className="object-cover"
                />
              ) : (
                <div className="flex h-full min-h-56 items-center justify-center bg-muted text-5xl font-bold text-muted-foreground">
                  {hero.title.charAt(0)}
                </div>
              )}
            </Link>
            <div className="flex flex-col justify-center gap-3 p-6">
              <span className="w-fit rounded-full bg-primary px-2 py-0.5 text-xs font-medium text-primary-foreground">
                Featured
              </span>
              <Link href={`/blog/${hero.slug}`}>
                <h2 className="text-2xl font-bold leading-tight group-hover:underline">
                  {hero.title}
                </h2>
              </Link>
              <p className="text-muted-foreground">{hero.excerpt}</p>
              <p className="text-sm text-muted-foreground">
                {hero.authorName} · {formatBlogDate(hero.publishedAt)} ·{" "}
                {hero.readingTimeMinutes} min read
              </p>
            </div>
          </article>
        </section>
        </Reveal>
      )}

      {latestItems.length > 0 && (
        <Reveal>
        <section aria-label="Latest articles" className="mb-12">
          <h2 className="mb-4 text-xl font-semibold">Latest articles</h2>
          <LoadMoreArticles
            initial={latestItems}
            totalPages={totalPages}
            params={{ limit: PAGE_SIZE }}
          />
        </section>
        </Reveal>
      )}

      {popularItems.length > 0 && (
        <Reveal>
        <section aria-label="Popular articles" className="mb-12">
          <h2 className="mb-4 text-xl font-semibold">Popular right now</h2>
          <ol className="grid gap-3 md:grid-cols-2">
            {popularItems.map((post, i) => (
              <li key={post.id}>
                <Link
                  href={`/blog/${post.slug}`}
                  className="flex items-baseline gap-3 rounded-xl border border-border bg-card p-4 hover:shadow-md"
                >
                  <span className="text-2xl font-bold text-muted-foreground">
                    {i + 1}
                  </span>
                  <span>
                    <span className="block font-medium leading-snug">{post.title}</span>
                    <span className="mt-1 block text-xs text-muted-foreground">
                      {post.authorName} · {formatBlogDate(post.publishedAt)} ·{" "}
                      {post.viewCount} reads
                    </span>
                  </span>
                </Link>
              </li>
            ))}
          </ol>
        </section>
        </Reveal>
      )}

      {tags.length > 0 && (
        <Reveal>
        <section aria-label="Blog tags">
          <h2 className="mb-3 text-xl font-semibold">Browse topics</h2>
          <div className="flex flex-wrap gap-2">
            {tags.map((tag) => (
              <Link
                key={tag.id}
                href={`/blog/tag/${tag.slug}`}
                className="rounded-full bg-secondary px-3 py-1 text-sm text-secondary-foreground hover:underline"
              >
                #{tag.name}
              </Link>
            ))}
          </div>
        </section>
        </Reveal>
      )}

    </Container>
  );
}
