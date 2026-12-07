import type { Metadata } from "next";
import { notFound } from "next/navigation";

import { BlogArchive } from "@/features/blog/components/blog-archive";
import { blogService } from "@/services/blog.service";

async function findCategory(slug: string) {
  const categories = await blogService.categories().catch(() => []);
  return categories.find((c) => c.slug === slug) ?? null;
}

export async function generateMetadata({
  params,
}: {
  params: Promise<{ slug: string }>;
}): Promise<Metadata> {
  const { slug } = await params;
  const category = await findCategory(slug);
  if (!category) return { title: "Category not found | Cartznz" };
  return {
    title: `${category.name} — Blog | Cartznz`,
    description: category.description || `Articles in ${category.name} on the Cartznz blog.`,
    alternates: { canonical: `/blog/category/${slug}` },
  };
}

export default async function BlogCategoryPage({
  params,
}: {
  params: Promise<{ slug: string }>;
}) {
  const { slug } = await params;
  const category = await findCategory(slug);
  if (!category) notFound();
  return (
    <BlogArchive
      title={category.name}
      description={category.description || undefined}
      params={{ category: slug }}
      emptyMessage="No articles in this category yet."
    />
  );
}
