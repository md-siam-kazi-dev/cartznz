import type { Metadata } from "next";
import type { ReactNode } from "react";
import Link from "next/link";

/** Account pages are private — never index them. */
export const metadata: Metadata = {
  robots: { index: false, follow: false },
};

import { Container } from "@/components/shared/container";

const NAV = [
  { href: "/account", label: "Overview" },
  { href: "/account/orders", label: "Orders" },
  { href: "/account/addresses", label: "Addresses" },
  { href: "/account/wishlist", label: "Wishlist" },
  { href: "/account/security", label: "Security" },
];

/** Customer account shell — DESIGN.md section 12. Route access is
 *  UX-gated by src/proxy.ts; the backend enforces auth on every API. */
export default function AccountLayout({ children }: { children: ReactNode }) {
  return (
    <Container as="main" className="py-10">
      <div className="grid gap-8 md:grid-cols-[220px_1fr]">
        <aside className="flex flex-col gap-1">
          <h1 className="mb-3 text-xl font-semibold tracking-tight">My account</h1>
          <nav className="flex flex-row flex-wrap gap-1 md:flex-col">
            {NAV.map((item) => (
              <Link
                key={item.href}
                href={item.href}
                className="rounded-md px-3 py-2 text-sm font-medium underline-offset-4 hover:bg-accent hover:underline"
              >
                {item.label}
              </Link>
            ))}
          </nav>
        </aside>
        <section className="min-w-0">{children}</section>
      </div>
    </Container>
  );
}
