"use client";

import { useEffect, type ReactNode } from "react";
import { useRouter } from "next/navigation";

import { meAction } from "@/actions/auth";

/**
 * Inverse of the admin gate: wraps pages that only make sense for
 * signed-out visitors (login, register). A user who already has a
 * valid session is sent to the storefront home instead of seeing a
 * sign-in or sign-up form for a session they already have.
 *
 * The check runs on the client after mount (session-validated via
 * meAction, not just cookie presence, so a stale cookie never traps
 * a signed-out visitor away from the form). Keeping it off the
 * server lets these pages prerender statically — server-side guest
 * checks made them stream per request, which caused a hydration
 * mismatch and layout shift under PageSpeed. A signed-in visitor
 * may glimpse the form for a moment before the redirect lands.
 */
export function GuestOnly({ children }: { children: ReactNode }) {
  const router = useRouter();

  useEffect(() => {
    let cancelled = false;
    meAction()
      .then((result) => {
        if (!cancelled && result.ok) {
          router.replace("/");
        }
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [router]);

  return <>{children}</>;
}
