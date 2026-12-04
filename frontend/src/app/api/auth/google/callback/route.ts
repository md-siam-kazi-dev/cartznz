import { cookies } from "next/headers";
import { NextResponse } from "next/server";

import { backend, BackendError } from "@/server/backend";
import type { User } from "@/types/user";

/**
 * Google sign-in callback (Route Handler).
 *
 * Google redirects the browser here with ?code & ?state. We check the
 * state against the HttpOnly cookie minted by /api/auth/google (CSRF),
 * then hand the code to the Rust backend (POST /auth/google), which
 * exchanges it, verifies the ID token against Google's JWKS, and
 * issues the normal session — its Set-Cookie headers are propagated
 * onto this origin by the backend client, exactly like password
 * login. Outcomes:
 *   success            → /
 *   backend 403        → /login?error=account_blocked
 *   backend 501        → /login?error=google_not_configured
 *   anything else      → /login?error=google_failed
 */
export async function GET(request: Request) {
  const url = new URL(request.url);
  const { origin } = url;
  const fail = (error: string) =>
    NextResponse.redirect(new URL(`/login?error=${error}`, origin));

  const store = await cookies();
  const expectedState = store.get("google_oauth_state")?.value;
  // The state is single-use: clear it whatever happens next.
  store.set("google_oauth_state", "", {
    httpOnly: true,
    path: "/api/auth/google",
    maxAge: 0,
    sameSite: "lax",
    secure: process.env.NODE_ENV === "production",
  });

  const code = url.searchParams.get("code");
  const state = url.searchParams.get("state");
  const oauthError = url.searchParams.get("error");

  if (oauthError || !code || !state || !expectedState || state !== expectedState) {
    return fail("google_failed");
  }

  try {
    await backend.post<User>("/auth/google", {
      code,
      redirect_uri: `${origin}/api/auth/google/callback`,
    });
  } catch (err) {
    if (err instanceof BackendError) {
      if (err.status === 403) return fail("account_blocked");
      if (err.code === "GOOGLE_AUTH_NOT_CONFIGURED") {
        return fail("google_not_configured");
      }
    }
    return fail("google_failed");
  }

  return NextResponse.redirect(new URL("/", origin));
}
