/**
 * Allowlist HTML sanitizer for product descriptions.
 *
 * Why hand-rolled: the previous sanitizer (isomorphic-dompurify)
 * loads jsdom on the server, and jsdom fails to load in Vercel's
 * SSR runtime (ERR_REQUIRE_ESM from html-encoding-sniffer), which
 * took every product page down. This module has zero dependencies
 * and runs anywhere.
 *
 * Approach: tokenize the markup and REBUILD it from an allowlist.
 * Text is entity-decoded then escaped; allowed tags are re-emitted
 * with only allowlisted attributes (values re-escaped, URLs
 * restricted to http/https); script/style/iframe and similar
 * elements are dropped together with their contents; every other
 * tag is dropped while its text is kept.
 */

const ALLOWED_TAGS = new Set([
  "p", "br", "b", "strong", "i", "em", "u", "s",
  "ul", "ol", "li", "div", "span",
  "img", "table", "thead", "tbody", "tfoot", "tr", "td", "th",
  "h1", "h2", "h3", "h4", "h5", "h6",
  "blockquote", "a", "hr",
  // Article content (blog): code blocks and captioned figures.
  "pre", "code", "figure", "figcaption",
  // iframes are special-cased in the main loop (YouTube only).
  "iframe",
]);

/** Only YouTube embed players may be iframed into an article. */
const YOUTUBE_EMBED =
  /^https:\/\/(www\.)?(youtube\.com|youtube-nocookie\.com)\/embed\/[\w-]+(\?.*)?$/;

/** Elements removed together with everything inside them. */
const DROP_CONTENT_TAGS = new Set([
  "script", "style", "iframe", "object", "embed", "form",
  "textarea", "select", "button", "title", "noscript",
  "template", "svg", "math", "video", "audio", "canvas",
]);

const VOID_TAGS = new Set(["br", "img", "hr"]);

function escapeText(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

function escapeAttr(value: string): string {
  return escapeText(value).replace(/"/g, "&quot;");
}

const NAMED_ENTITIES: Record<string, string> = {
  nbsp: " ", amp: "&", lt: "<", gt: ">", quot: '"', apos: "'",
  rsquo: "'", lsquo: "'", rdquo: '"', ldquo: '"',
  hellip: "…", mdash: "—", ndash: "–", copy: "©", reg: "®",
  trade: "™", deg: "°", middot: "·", bull: "•",
};

/** Decode named + numeric entities; unknown ones pass through. */
function decodeEntities(text: string): string {
  return text.replace(/&(#x?[0-9a-fA-F]+|[a-zA-Z][a-zA-Z0-9]*);/g, (whole, body: string) => {
    if (body.startsWith("#")) {
      const isHex = body[1] === "x" || body[1] === "X";
      const code = Number.parseInt(body.slice(isHex ? 2 : 1), isHex ? 16 : 10);
      if (Number.isFinite(code) && code > 0 && code <= 0x10ffff) {
        try {
          return String.fromCodePoint(code);
        } catch {
          return whole;
        }
      }
      return whole;
    }
    return NAMED_ENTITIES[body] ?? whole;
  });
}

function isSafeUrl(value: string): boolean {
  const trimmed = value.trim().toLowerCase();
  return (
    trimmed.startsWith("https://") ||
    trimmed.startsWith("http://") ||
    trimmed.startsWith("mailto:")
  );
}

/** Parse a tag's attribute string into a name → value map. */
function parseAttrs(raw: string): Map<string, string> {
  const attrs = new Map<string, string>();
  const re = /([a-zA-Z][a-zA-Z0-9-]*)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'=<>`]+)))?/g;
  let match: RegExpExecArray | null;
  while ((match = re.exec(raw)) !== null) {
    const name = match[1].toLowerCase();
    const value = match[2] ?? match[3] ?? match[4] ?? "";
    if (!attrs.has(name)) attrs.set(name, decodeEntities(value));
  }
  return attrs;
}

/** Rebuild one allowed tag with only its allowlisted attributes. */
function renderTag(name: string, rawAttrs: string, closing: boolean): string {
  if (closing) return `</${name}>`;
  const attrs = parseAttrs(rawAttrs);
  const kept: string[] = [];
  if (name === "img") {
    const src = attrs.get("src");
    if (!src || !isSafeUrl(src)) return ""; // an img without a safe src is nothing
    kept.push(`src="${escapeAttr(src)}"`);
    // Always emit alt (empty = decorative) so description images
    // never fail the alt-text audit; CJ HTML rarely provides one.
    kept.push(`alt="${escapeAttr(attrs.get("alt") ?? "")}"`);
    kept.push('loading="lazy"');
  } else if (name === "a") {
    const href = attrs.get("href");
    if (href && isSafeUrl(href)) {
      kept.push(`href="${escapeAttr(href)}"`, 'target="_blank"', 'rel="noopener noreferrer"');
    }
  } else if (name === "td" || name === "th") {
    for (const key of ["colspan", "rowspan"]) {
      const value = attrs.get(key);
      if (value && /^\d{1,2}$/.test(value)) kept.push(`${key}="${value}"`);
    }
  }
  return kept.length > 0 ? `<${name} ${kept.join(" ")}>` : `<${name}>`;
}

export function sanitizeDescriptionHtml(html: string): string {
  let out = "";
  let rest = html;
  // While non-null, we are inside a drop-content element with
  // this tag name and nesting depth.
  let dropping: { tag: string; depth: number } | null = null;

  while (rest.length > 0) {
    const lt = rest.indexOf("<");
    if (lt === -1) {
      if (!dropping) out += escapeText(decodeEntities(rest));
      break;
    }
    if (lt > 0 && !dropping) {
      out += escapeText(decodeEntities(rest.slice(0, lt)));
    }
    const after = rest.slice(lt);
    if (after.startsWith("<!--")) {
      const end = after.indexOf("-->");
      if (end === -1) break;
      rest = after.slice(end + 3);
      continue;
    }
    const gt = after.indexOf(">");
    if (gt === -1) break; // unterminated tag: drop the tail
    const inner = after.slice(1, gt);
    rest = after.slice(gt + 1);

    const closing = inner.trimStart().startsWith("/");
    const nameMatch = /^\/?\s*([a-zA-Z][a-zA-Z0-9]*)/.exec(inner.trimStart());
    if (!nameMatch) continue; // declarations, PIs, stray "<>": drop
    const name = nameMatch[1].toLowerCase();
    const rawAttrs = inner.trimStart().slice(nameMatch[0].length);

    if (dropping) {
      if (name === dropping.tag) {
        dropping.depth += closing ? -1 : 1;
        if (dropping.depth <= 0) dropping = null;
      }
      continue;
    }
    if (name === "iframe") {
      if (closing) {
        out += "</iframe>";
        continue;
      }
      const src = parseAttrs(rawAttrs).get("src") ?? "";
      if (!YOUTUBE_EMBED.test(src.trim())) {
        // Not a YouTube embed: drop the element and its contents.
        dropping = { tag: "iframe", depth: 1 };
        continue;
      }
      out += `<iframe src="${escapeAttr(src.trim())}" loading="lazy" allowfullscreen title="YouTube video player">`;
      continue;
    }
    if (DROP_CONTENT_TAGS.has(name)) {
      if (!closing && !VOID_TAGS.has(name)) dropping = { tag: name, depth: 1 };
      continue;
    }
    if (!ALLOWED_TAGS.has(name)) continue; // drop the tag, keep its text
    out += renderTag(name, rawAttrs, closing);
  }
  return out;
}
