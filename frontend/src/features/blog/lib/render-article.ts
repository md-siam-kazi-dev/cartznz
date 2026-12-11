import { sanitizeDescriptionHtml } from "@/features/products/lib/sanitize-description";

export interface TocEntry {
  id: string;
  text: string;
  level: 2 | 3;
}

export interface RenderedArticle {
  html: string;
  toc: TocEntry[];
}

/**
 * Prepare stored article HTML for the public page: sanitize it
 * with the shared allowlist sanitizer (scripts, handlers, inline
 * styles and non-YouTube iframes never survive), then give every
 * h2/h3 an anchor id and collect the table of contents. The id
 * injection runs on the SANITIZED output, whose heading tags are
 * guaranteed attribute-free, so a plain pattern is safe here.
 */
export function renderArticleHtml(contentHtml: string): RenderedArticle {
  const clean = sanitizeDescriptionHtml(contentHtml);
  const toc: TocEntry[] = [];
  let counter = 0;
  const html = clean.replace(
    /<h([23])>([\s\S]*?)<\/h\1>/g,
    (_match, level: string, inner: string) => {
      counter += 1;
      const id = `section-${counter}`;
      const text = inner.replace(/<[^>]*>/g, "").trim();
      if (text) {
        toc.push({ id, text, level: Number(level) as 2 | 3 });
      }
      return `<h${level} id="${id}">${inner}</h${level}>`;
    },
  );
  return { html, toc };
}

/** Format an ISO date for bylines, e.g. "7 Dec 2026". */
export function formatBlogDate(iso: string | null): string {
  if (!iso) return "";
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return "";
  // timeZone pinned to UTC: the server renders in UTC, and a
  // visitor in another timezone must hydrate the same text or
  // React reports a hydration mismatch (dates near midnight UTC
  // shift a day in US timezones).
  return new Intl.DateTimeFormat("en-GB", {
    day: "numeric",
    month: "short",
    year: "numeric",
    timeZone: "UTC",
  }).format(date);
}
