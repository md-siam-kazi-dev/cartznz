import type { ReactNode } from "react";
import { redirect } from "next/navigation";

import { meAction } from "@/actions/auth";

/**
 * Inverse of the admin gate: wraps pages that only make sense for
 * signed-out visitors (login, register). A user who already has a
 * valid session is sent to the storefront home instead of seeing a
 * sign-in or sign-up form for a session they already have.
 *
 * The check is session-validated (meAction asks the backend), not
 * just cookie presence, so a stale cookie never traps a signed-out
 * visitor away from the login form. Pages using this opt into
 * per-request rendering with connection() so the form is in the
 * first HTML instead of streaming in behind a Suspense hole
 * (which caused a hydration mismatch + layout shift).
 */
export async function GuestOnly({ children }: { children: ReactNode }) {
  const result = await meAction();
  if (result.ok) {
    redirect("/");
  }
  return <>{children}</>;
}
