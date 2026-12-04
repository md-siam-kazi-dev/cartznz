import { cookies } from "next/headers";
import { NextResponse } from "next/server";

/**
 * Google sign-in start (Route Handler).
 *
 * The browser dance must start and finish on THIS origin so the
 * backend's session cookies — propagated by src/server/backend.ts in
 * the callback handler — are set for the storefront domain (the BFF
 * pattern). This handler only mints a CSRF `state`, parks it in a
 * short-lived HttpOnly cookie, and redirects to Google's consent
 * screen. The authorization code comes back to
 * /api/auth/google/callback, which exchanges it via the Rust backend
 * (the client secret never reaches the browser or this frontend's
 * env — it lives only in the backend's GOOGLE_CLIENT_SECRET).
 */
export async function GET(request: Request) {
  const { origin } = new URL(request.url);
  const clientId = process.env.GOOGLE_CLIENT_ID;

  if (!clientId) {
    return NextResponse.redirect(
      new URL("/login?error=google_not_configured", origin),
    );
  }

  const state = crypto.randomUUID();
  const store = await cookies();
  store.set("google_oauth_state", state, {
    httpOnly: true,
    // Scoped to the OAuth endpoints; the callback lives under this path.
    path: "/api/auth/google",
    maxAge: 600,
    sameSite: "lax",
    secure: process.env.NODE_ENV === "production",
  });

  const params = new URLSearchParams({
    client_id: clientId,
    redirect_uri: `${origin}/api/auth/google/callback`,
    response_type: "code",
    scope: "openid email profile",
    state,
    prompt: "select_account",
  });

  return NextResponse.redirect(
    `https://accounts.google.com/o/oauth2/v2/auth?${params.toString()}`,
  );
}
