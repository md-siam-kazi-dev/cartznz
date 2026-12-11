"use client";

import { Suspense, useState, useSyncExternalStore } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { Heart, Menu, ShoppingCart, X } from "lucide-react";
import { useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { Container } from "@/components/shared/container";
import { ThemeToggle } from "@/components/shared/theme-toggle";
import { SearchBox } from "@/components/storefront/search-box";
import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import { useCurrentUser } from "@/hooks/use-current-user";
import { authService } from "@/services/auth.service";
import { useCart } from "@/hooks/use-cart";

/**
 * Storefront header. Desktop: one row — logo, Shop, search, account,
 * theme toggle, wishlist, cart. Mobile: the row keeps only the logo,
 * theme toggle, wishlist, cart and a hamburger button; search gets
 * its own full-width row, and Shop / account / Login / Register live
 * in the hamburger panel. (The previous single row squeezed all of
 * it into 360px and wrapped over itself.)
 */
export function Header() {
  // Auth/cart state comes from client queries and persisted storage;
  // render the neutral placeholder until mounted so the first client
  // render always matches the server HTML (no hydration mismatch
  // when a query resolves before hydration finishes).
  const mounted = useSyncExternalStore(
    () => () => {},
    () => true,
    () => false,
  );
  const { count: cartCount } = useCart();
  const count = mounted ? cartCount : 0;
  const router = useRouter();
  const queryClient = useQueryClient();
  const { data: user, isLoading } = useCurrentUser();
  const [menuOpen, setMenuOpen] = useState(false);
  const closeMenu = () => setMenuOpen(false);

  async function onLogout() {
    try {
      await authService.logout();
    } catch {
      // Even if the API call fails, drop the cached user and move on;
      // the cookie is cleared by the backend on success only.
    }
    queryClient.setQueryData(["auth", "me"], null);
    queryClient.removeQueries({ queryKey: ["auth", "me"] });
    toast.success("Signed out");
    setMenuOpen(false);
    router.push("/");
    router.refresh();
  }

  const cartLink = (
    <Link
      href="/cart"
      className="relative inline-flex items-center gap-2 text-sm font-medium"
      aria-label={`Cart, ${count} items`}
    >
      <ShoppingCart className="h-5 w-5" />
      {count > 0 && (
        <span className="absolute -right-2 -top-2 flex h-5 w-5 items-center justify-center rounded-full bg-primary text-[11px] font-semibold text-primary-foreground">
          {count}
        </span>
      )}
    </Link>
  );

  return (
    <header className="sticky top-0 z-50 border-b border-border bg-background">
      <Container>
        <div className="flex h-16 items-center gap-3 sm:gap-6">
          <button
            type="button"
            className="inline-flex size-9 shrink-0 items-center justify-center rounded-md hover:bg-accent md:hidden"
            aria-expanded={menuOpen}
            aria-controls="mobile-nav"
            aria-label={menuOpen ? "Close menu" : "Open menu"}
            onClick={() => setMenuOpen((open) => !open)}
          >
            {menuOpen ? <X className="h-5 w-5" /> : <Menu className="h-5 w-5" />}
          </button>
          <Link href="/" className="shrink-0 text-lg font-bold tracking-tight">
            CARTZNZ
          </Link>
          <Link
            href="/products"
            className="hidden shrink-0 text-sm font-medium underline-offset-4 hover:underline md:inline"
          >
            Shop
          </Link>
          <Link
            href="/blog"
            className="hidden shrink-0 text-sm font-medium underline-offset-4 hover:underline md:inline"
          >
            Blog
          </Link>
          <Suspense fallback={null}>
            <SearchBox className="hidden max-w-md md:block" />
          </Suspense>
          <nav className="ml-auto flex shrink-0 items-center gap-3 sm:gap-4">
            {/* Account actions: desktop only — mobile uses the menu. */}
            <div className="hidden items-center gap-4 md:flex">
              {!mounted || isLoading ? (
                <>
                  {/* Quiet placeholder while the session resolves, so
                      the header does not shift when the user arrives. */}
                  <Skeleton className="h-4 w-20" />
                  <Skeleton className="h-9 w-20" />
                </>
              ) : user ? (
                <>
                  <Link
                    href="/account"
                    className="text-sm font-medium underline-offset-4 hover:underline"
                  >
                    {user.name}
                  </Link>
                  <Button variant="ghost" size="sm" onClick={onLogout}>
                    Logout
                  </Button>
                </>
              ) : (
                <>
                  <Link
                    href="/login"
                    className="text-sm font-medium underline-offset-4 hover:underline"
                  >
                    Login
                  </Link>
                  <Button asChild size="sm">
                    <Link href="/register">Register</Link>
                  </Button>
                </>
              )}
            </div>
            <ThemeToggle />
            <Link
              href="/wishlist"
              className="relative inline-flex items-center gap-2 text-sm font-medium"
              aria-label="Wishlist"
            >
              <Heart className="h-5 w-5" />
            </Link>
            {cartLink}
          </nav>
        </div>

        {/* Mobile search: its own row, always visible. */}
        <div className="pb-3 md:hidden">
          <Suspense fallback={null}>
            <SearchBox />
          </Suspense>
        </div>

        {/* Mobile menu panel. */}
        {menuOpen && (
          <nav
            id="mobile-nav"
            aria-label="Mobile"
            className="border-t border-border py-3 md:hidden"
          >
            <ul className="flex flex-col">
              <li>
                <Link
                  href="/products"
                  className="block rounded-md px-2 py-2.5 text-sm font-medium hover:bg-accent"
                  onClick={closeMenu}
                >
                  Shop
                </Link>
              </li>
              <li>
                <Link
                  href="/blog"
                  className="block rounded-md px-2 py-2.5 text-sm font-medium hover:bg-accent"
                  onClick={closeMenu}
                >
                  Blog
                </Link>
              </li>
              <li>
                <Link
                  href="/wishlist"
                  className="block rounded-md px-2 py-2.5 text-sm font-medium hover:bg-accent"
                  onClick={closeMenu}
                >
                  Wishlist
                </Link>
              </li>
              <li>
                <Link
                  href="/cart"
                  className="block rounded-md px-2 py-2.5 text-sm font-medium hover:bg-accent"
                  onClick={closeMenu}
                >
                  Cart{count > 0 ? ` (${count})` : ""}
                </Link>
              </li>
              {user ? (
                <>
                  <li>
                    <Link
                      href="/account"
                      className="block rounded-md px-2 py-2.5 text-sm font-medium hover:bg-accent"
                      onClick={closeMenu}
                    >
                      My account ({user.name})
                    </Link>
                  </li>
                  <li>
                    <button
                      type="button"
                      onClick={onLogout}
                      className="block w-full rounded-md px-2 py-2.5 text-left text-sm font-medium hover:bg-accent"
                    >
                      Logout
                    </button>
                  </li>
                </>
              ) : (
                <>
                  <li>
                    <Link
                      href="/login"
                      className="block rounded-md px-2 py-2.5 text-sm font-medium hover:bg-accent"
                      onClick={closeMenu}
                    >
                      Login
                    </Link>
                  </li>
                  <li>
                    <Link
                      href="/register"
                      className="block rounded-md px-2 py-2.5 text-sm font-medium hover:bg-accent"
                      onClick={closeMenu}
                    >
                      Register
                    </Link>
                  </li>
                </>
              )}
            </ul>
          </nav>
        )}
      </Container>
    </header>
  );
}
