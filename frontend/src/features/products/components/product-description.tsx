import { sanitizeDescriptionHtml } from "../lib/sanitize-description";

const HTML_TAG = /<\/?[a-z][\s\S]*?>/i;

/**
 * A product's Description section. Descriptions are normally
 * plain text (CJ imports are converted to text on the way in) and
 * render with line breaks preserved. A description that still
 * contains HTML — e.g. a product imported before that conversion,
 * or markup pasted into the admin editor — is rendered as
 * formatted content instead of showing raw tags to shoppers.
 *
 * The HTML is sanitized first with the dependency-free allowlist
 * sanitizer (see lib/sanitize-description.ts): CJ descriptions
 * come from third-party sellers, so scripts, event handlers,
 * inline styles and unsafe URLs never reach the page. Only
 * simple formatting tags survive, and the wrapper classes keep
 * embedded images and tables inside the layout.
 */
export function ProductDescription({ description }: { description: string }) {
  if (!HTML_TAG.test(description)) {
    return (
      <p className="whitespace-pre-line text-muted-foreground">{description}</p>
    );
  }

  const clean = sanitizeDescriptionHtml(description);

  return (
    <div
      className="text-muted-foreground [&_a]:underline [&_img]:my-3 [&_img]:h-auto [&_img]:max-w-full [&_img]:rounded-xl [&_li]:my-0.5 [&_ol]:list-decimal [&_ol]:pl-5 [&_p]:my-2 [&_table]:my-3 [&_table]:w-full [&_table]:border-collapse [&_td]:border [&_td]:border-border [&_td]:p-2 [&_th]:border [&_th]:border-border [&_th]:p-2 [&_th]:text-left [&_ul]:list-disc [&_ul]:pl-5"
      dangerouslySetInnerHTML={{ __html: clean }}
    />
  );
}
