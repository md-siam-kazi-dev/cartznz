import { NextResponse } from "next/server";
import type { NextRequest } from "next/server";

/**
 * UX-only route protection (Next 16 renamed `middleware` to `proxy` —
 * see node_modules/next/dist/docs/app/api-reference/file-conventions/proxy.md).
 *
 * This only improves UX: visitors without an access-token cookie are
 * bounced to /login instead of seeing a page that cannot load its data.
 * It is NOT a security boundary — the Rust backend independently
 * verifies the JWT on every protected API request.
 */
export function proxy(request: NextRequest) {
  const hasAccessToken = request.cookies.has("access_token");
  if (!hasAccessToken) {
    const loginUrl = new URL("/login", request.url);
    loginUrl.searchParams.set("next", request.nextUrl.pathname);
    return NextResponse.redirect(loginUrl);
  }
  return NextResponse.next();
}

export const config = {
  matcher: ["/account/:path*", "/admin/:path*", "/checkout", "/checkout/:path*"],
};
