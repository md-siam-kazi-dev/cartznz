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
  if (!tag) return { title: "Tag not found | Cartznz" };
  return {
    title: `#${tag.name} — Blog | Cartznz`,
    description: `Articles tagged ${tag.name} on the Cartznz blog.`,
    alternates: { canonical: `/blog/tag/${slug}` },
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
