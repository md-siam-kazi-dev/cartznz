import { Suspense, type ReactNode } from "react";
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
 * visitor away from the login form. Wrapped in Suspense like the
 * admin gate: reading the session is runtime data.
 */
export function GuestOnly({ children }: { children: ReactNode }) {
  return (
    <Suspense fallback={null}>
      <GuestGate>{children}</GuestGate>
    </Suspense>
  );
}

async function GuestGate({ children }: { children: ReactNode }) {
  const result = await meAction();
  if (result.ok) {
    redirect("/");
  }
  return <>{children}</>;
}
