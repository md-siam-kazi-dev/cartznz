import type { MetadataRoute } from "next";

import { APP_URL } from "@/constants";

/**
 * Robots directives (DESIGN.md §25): the public storefront is
 * crawlable; private and transactional areas are not. The matching
 * X-Robots-Tag headers live in next.config.ts, and private layouts
 * also emit meta robots noindex where they are server components.
 */
export default function robots(): MetadataRoute.Robots {
  return {
    rules: {
      userAgent: "*",
      allow: "/",
      disallow: [
        "/admin/",
        "/account/",
        "/checkout/",
        "/cart",
        "/wishlist",
        "/login",
        "/register",
        "/forgot-password",
        "/reset-password",
      ],
    },
    sitemap: `${APP_URL}/sitemap.xml`,
  };
}
