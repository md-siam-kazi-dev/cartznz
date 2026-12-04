import Link from "next/link";

import { Container } from "@/components/shared/container";
import { Footer } from "@/components/storefront/footer";
import { Header } from "@/components/storefront/header";

/**
 * Admin shell. Route access is gated by src/proxy.ts (UX only); every
 * admin API call is independently authorized by the Rust backend, and
 * non-admin users get a 403 surfaced in the page UI.
 */
export default function AdminLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <>
      <Header />
      <main className="flex flex-1 flex-col">
        <Container className="flex flex-1 flex-col gap-6 py-8 lg:flex-row">
          <aside className="w-full shrink-0 lg:w-52">
            <nav className="flex gap-2 lg:flex-col" aria-label="Admin">
              <span className="hidden px-3 pb-1 text-xs font-semibold uppercase tracking-widest text-muted-foreground lg:block">
                Admin
              </span>
              <Link
                href="/admin/products"
                className="rounded-md px-3 py-2 text-sm font-medium hover:bg-accent"
              >
                Products
              </Link>
              <Link
                href="/admin/categories"
                className="rounded-md px-3 py-2 text-sm font-medium hover:bg-accent"
              >
                Categories
              </Link>
              <Link
                href="/"
                className="rounded-md px-3 py-2 text-sm font-medium text-muted-foreground hover:bg-accent"
              >
                Back to store
              </Link>
            </nav>
          </aside>
          <div className="min-w-0 flex-1">{children}</div>
        </Container>
      </main>
      <Footer />
    </>
  );
}
