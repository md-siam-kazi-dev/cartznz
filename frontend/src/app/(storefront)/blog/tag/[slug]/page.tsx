import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { BlogArchive } from "@/features/blog/components/blog-archive";
import { blogService } from "@/services/blog.service";

async function findTag(slug: string) {
  const tags = await blogService.tags().catch(() => []);
  return tags.find((t) => t.slug === slug) ?? null;
}

export async function generateMetadata({
  params,
}: {
  params: Promise<{ slug: string }>;
}): Promise<Metadata> {
  const { slug } = await params;
  const tag = await findTag(slug);
  if (!tag) return { title: "Tag not found" };
  return {
    title: `#${tag.name} — Blog`,
    description: `Articles tagged ${tag.name} on the Cartznz blog.`,
    alternates: { canonical: `/blog/tag/${slug}` },
    // Tag archives are thin listings that duplicate the articles
    // themselves; left indexable they can outrank the article they
    // list (seen live: the Daily Planning tag page took the Time
    // Management query). Keep them crawlable for link flow, but out
    // of the index so the article is the result.
    robots: { index: false, follow: true },
  };
}

export default async function BlogTagPage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const tag = await findTag(slug);
  if (!tag) notFound();
  return (
    <BlogArchive
      title={`#${tag.name}`}
      params={{ tag: slug }}
      emptyMessage="No articles with this tag yet."
    />
  );
}
