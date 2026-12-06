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
  cacheComponents: true,
  partialPrefetching: true,
  reactCompiler: true,
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
    },
  },
  async headers() {
    return NOINDEX_AREAS.map((source) => ({
      source,
      headers: [{ key: "X-Robots-Tag", value: "noindex, nofollow" }],
    }));
  },
};

export default nextConfig;
