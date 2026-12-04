import { Suspense } from "react";
import { redirect } from "next/navigation";

import { meAction } from "@/actions/auth";
import AdminShell from "./admin-shell";

/**
 * Server-side role gate for every /admin route.
 *
 * Roles are exactly two: "customer" (the default every registration
 * gets — roles sent by the client are ignored by the backend) and
 * "admin" (granted manually, e.g. by editing the user's role in the
 * database, or via the seed_admin tool).
 *
 * - Not signed in → /login (src/proxy.ts usually catches this first;
 *   this is the backstop when the cookie exists but the session is
 *   no longer valid).
 * - Signed in but not an admin → / (the storefront home). A normal
 *   user never sees the admin UI or its 403 error states.
 * - Admin → the admin shell renders.
 *
 * This is the UX layer of the protection; the Rust backend remains
 * the real security boundary — its AdminUser extractor rejects every
 * non-admin call to /api/v1/admin/* with 403 regardless of the UI.
 *
 * The gate is wrapped in Suspense (Cache Components model): reading
 * the session is runtime data, so it streams in behind the boundary
 * instead of blocking prerendering of the route tree.
 */
export default function AdminLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <Suspense fallback={null}>
      <AdminGate>{children}</AdminGate>
    </Suspense>
  );
}

async function AdminGate({ children }: { children: React.ReactNode }) {
  const result = await meAction();

  if (!result.ok) {
    redirect("/login?next=/admin");
  }
  if (result.data.role !== "admin") {
    redirect("/");
  }

  return <AdminShell>{children}</AdminShell>;
}
