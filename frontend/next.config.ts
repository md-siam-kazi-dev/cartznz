import type { NextConfig } from "next";

/**
 * Private areas must never be indexed (DESIGN.md §25). robots.ts
 * disallows them for crawlers; this X-Robots-Tag header enforces
 * noindex even if a URL is linked from elsewhere.
 */
const NOINDEX_AREAS = [
  "/admin/:path*",
  "/account/:path*",
  "/checkout/:path*",
  "/cart",
  "/wishlist",
  "/login",
  "/register",
  "/forgot-password",
  "/reset-password",
];

const nextConfig: NextConfig = {
  // Standalone output: the production Docker image copies
  // .next/standalone and runs `node server.js` (see frontend/Dockerfile).
  output: "standalone",
  experimental: {
    serverActions: {
      // Product image uploads ride a Server Action as base64 JSON
      // (a 10 MB image is a ~13.3 MB payload); the default limit
      // for Server Action bodies is 1 MB.
      bodySizeLimit: "16mb",
    },
  },
  images: {
    // Catalog/blog image URLs come from data (ImgBB uploads, CJ
    // supplier CDN, placeholder hosts), so any HTTPS host is allowed
    // and Next/Vercel serves resized AVIF/WebP variants.
    remotePatterns: [{ protocol: "https", hostname: "**" }],
    formats: ["image/avif", "image/webp"],
    // Optimized variants are content-addressed by source URL; keep
    // them cached at the edge instead of re-optimizing hourly.
    minimumCacheTTL: 2678400,
  },
  cacheComponents: true,
  reactCompiler: true,
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
  // The domain served a Blogger site before Dec 2026; Google still
  // indexes those URLs. Send them to the matching blog content
  // instead of a 404 so rankings transfer.
  async redirects() {
    return [
      {
        source: "/2026/12/master-your-time-with-proven-time.html",
        destination: "/blog/time-management-guide",
        permanent: true,
      },
      {
        source: "/2026/12/the-ultimate-guide-to-understanding.html",
        destination: "/blog/smart-money-concepts-smc-beginners-guide",
        permanent: true,
      },
      { source: "/2026/:path*", destination: "/blog", permanent: true },
      { source: "/search/label/:path*", destination: "/blog", permanent: true },
    ];
  },
  async headers() {
    return [
      {
        // Baseline security headers for every route. The CSP is the
        // safe subset (framing/base/object) — a full script-src policy
        // needs per-request nonces for Next's inline bootstrap and is
        // a separate change. COOP allows popups so Google sign-in
        // keeps working.
        source: "/:path*",
        headers: [
          {
            key: "Strict-Transport-Security",
            value: "max-age=63072000; includeSubDomains",
          },
          { key: "X-Content-Type-Options", value: "nosniff" },
          { key: "Referrer-Policy", value: "strict-origin-when-cross-origin" },
          { key: "X-Frame-Options", value: "DENY" },
          {
            key: "Cross-Origin-Opener-Policy",
            value: "same-origin-allow-popups",
          },
          {
            key: "Permissions-Policy",
            value: "camera=(), microphone=(), geolocation=()",
          },
          {
            key: "Content-Security-Policy",
            value: "frame-ancestors 'none'; base-uri 'self'; object-src 'none'",
          },
        ],
      },
      ...NOINDEX_AREAS.map((source) => ({
        source,
        headers: [{ key: "X-Robots-Tag", value: "noindex, nofollow" }],
      })),
    ];
  },
};

export default nextConfig;
