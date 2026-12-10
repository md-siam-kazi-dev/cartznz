import { APP_URL } from "@/constants";
import { backend } from "@/server/backend";
import type { Paginated } from "@/types/api";
import type { BlogPostSummary } from "@/types/blog";

/**
 * RSS 2.0 feed for the blog (latest 20 published articles).
 * Served from the store domain; reads through the server-only
 * backend client like the sitemap does.
 */
export async function GET() {
  let items: BlogPostSummary[] = [];
  try {
    const data = await backend.get<Paginated<BlogPostSummary>>(
      "/blog/posts?limit=20",
    );
    items = data.items;
  } catch {
    items = [];
  }

  const escape = (value: string) =>
    value
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;")
      .replace(/"/g, "&quot;");

  const entries = items
    .map((post) => {
      const link = `${APP_URL}/blog/${post.slug}`;
      const pubDate = post.publishedAt
        ? new Date(post.publishedAt).toUTCString()
        : new Date(post.updatedAt).toUTCString();
      return `    <item>
      <title>${escape(post.title)}</title>
      <link>${link}</link>
      <guid isPermaLink="true">${link}</guid>
      <description>${escape(post.excerpt)}</description>
      <pubDate>${pubDate}</pubDate>
    </item>`;
    })
    .join("\n");

  const xml = `<?xml version="1.0" encoding="UTF-8"?>
<rss version="2.0" xmlns:atom="http://www.w3.org/2005/Atom">
  <channel>
    <title>Cartznz Blog</title>
    <link>${APP_URL}/blog</link>
    <atom:link href="${APP_URL}/blog/rss.xml" rel="self" type="application/rss+xml" />
    <description>Guides, tips and insights from Cartznz across many topics — trading, productivity, buying guides and more.</description>
    <language>en</language>
${entries}
  </channel>
</rss>`;

  return new Response(xml, {
    headers: {
      "Content-Type": "application/rss+xml; charset=utf-8",
      "Cache-Control": "public, max-age=3600",
    },
  });
}
