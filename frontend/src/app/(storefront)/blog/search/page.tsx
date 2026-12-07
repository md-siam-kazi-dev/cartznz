import type { Metadata } from "next";

import { Container } from "@/components/shared/container";
import { BlogArchive } from "@/features/blog/components/blog-archive";

export const metadata: Metadata = {
  title: "Search articles | Cartznz Blog",
  robots: { index: false, follow: true },
};

export default async function BlogSearchPage({
  searchParams,
}: {
  searchParams: Promise<{ q?: string }>;
}) {
  const { q } = await searchParams;
  const query = (q ?? "").trim();

  return (
    <>
      <Container className="pt-8">
        <form action="/blog/search" method="get" className="flex gap-2" role="search">
          <input
            type="search"
            name="q"
            defaultValue={query}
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
      </Container>
      {query ? (
        <BlogArchive
          title={`Results for “${query}”`}
          params={{ q: query }}
          emptyMessage={`No articles matched “${query}”. Try different words, or browse the latest guides on the blog homepage.`}
        />
      ) : (
        <Container className="py-8">
          <p className="text-muted-foreground">
            Type a word or phrase above to search article titles and content.
          </p>
        </Container>
      )}
    </>
  );
}
