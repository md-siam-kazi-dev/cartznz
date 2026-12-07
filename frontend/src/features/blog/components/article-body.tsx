import { renderArticleHtml, type TocEntry } from "@/features/blog/lib/render-article";

/**
 * The article body: sanitized HTML with typographic styling, plus
 * a table-of-contents nav when the article has enough headings.
 * Server component — the HTML was sanitized by renderArticleHtml.
 */
export function ArticleBody({ contentHtml }: { contentHtml: string }) {
  const { html, toc } = renderArticleHtml(contentHtml);
  return (
    <div>
      {toc.length >= 3 && (
        <nav
          aria-label="Table of contents"
          className="mb-8 rounded-xl border border-border bg-muted/40 p-4"
        >
          <p className="mb-2 text-sm font-semibold">Contents</p>
          <ul className="space-y-1 text-sm">
            {toc.map((entry: TocEntry) => (
              <li key={entry.id} className={entry.level === 3 ? "pl-4" : undefined}>
                <a href={`#${entry.id}`} className="text-muted-foreground hover:underline">
                  {entry.text}
                </a>
              </li>
            ))}
          </ul>
        </nav>
      )}
      <div
        className="max-w-none text-foreground/90 [&_a]:font-medium [&_a]:underline [&_blockquote]:border-l-4 [&_blockquote]:border-border [&_blockquote]:pl-4 [&_blockquote]:italic [&_code]:rounded [&_code]:bg-muted [&_code]:px-1 [&_code]:py-0.5 [&_code]:text-sm [&_figcaption]:mt-1 [&_figcaption]:text-center [&_figcaption]:text-sm [&_figcaption]:text-muted-foreground [&_h2]:mb-3 [&_h2]:mt-10 [&_h2]:scroll-mt-24 [&_h2]:text-2xl [&_h2]:font-bold [&_h3]:mb-2 [&_h3]:mt-8 [&_h3]:scroll-mt-24 [&_h3]:text-xl [&_h3]:font-semibold [&_iframe]:my-4 [&_iframe]:aspect-video [&_iframe]:w-full [&_iframe]:rounded-xl [&_img]:my-4 [&_img]:h-auto [&_img]:max-w-full [&_img]:rounded-xl [&_li]:my-1 [&_ol]:list-decimal [&_ol]:pl-6 [&_p]:my-3 [&_p]:leading-7 [&_pre]:my-4 [&_pre]:overflow-x-auto [&_pre]:rounded-xl [&_pre]:bg-muted [&_pre]:p-4 [&_pre]:text-sm [&_table]:my-4 [&_table]:w-full [&_table]:border-collapse [&_td]:border [&_td]:border-border [&_td]:p-2 [&_th]:border [&_th]:border-border [&_th]:p-2 [&_th]:text-left [&_ul]:list-disc [&_ul]:pl-6"
        dangerouslySetInnerHTML={{ __html: html }}
      />
    </div>
  );
}
