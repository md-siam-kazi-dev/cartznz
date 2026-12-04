"use client";

import { Suspense } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { Heart, ShoppingCart } from "lucide-react";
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

export function Header() {
  const { count } = useCart();
  const router = useRouter();
  const queryClient = useQueryClient();
  const { data: user, isLoading } = useCurrentUser();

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
    router.push("/");
    router.refresh();
  }

  return (
    <header className="sticky top-0 z-50 border-b border-border bg-background">
      <Container className="flex h-16 items-center gap-6">
        <Link href="/" className="shrink-0 text-lg font-bold tracking-tight">
          CARTZNZ
        </Link>
        <Link
          href="/products"
          className="hidden shrink-0 text-sm font-medium underline-offset-4 hover:underline sm:inline"
        >
          Shop
        </Link>
        <Suspense fallback={null}>
          <SearchBox />
        </Suspense>
        <nav className="ml-auto flex shrink-0 items-center gap-4">
          {isLoading ? (
            <>
              {/* Quiet placeholder while the session resolves, sized
                  like the account link + button it precedes so the
                  header does not shift when the user arrives. */}
              <Skeleton className="hidden h-4 w-20 sm:block" />
              <Skeleton className="h-9 w-20" />
            </>
          ) : user ? (
              <>
                <Link
                  href="/account"
                  className="hidden text-sm font-medium underline-offset-4 hover:underline sm:inline"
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
          <ThemeToggle />
          <Link
            href="/wishlist"
            className="relative inline-flex items-center gap-2 text-sm font-medium"
            aria-label="Wishlist"
          >
            <Heart className="h-5 w-5" />
          </Link>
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
        </nav>
      </Container>
    </header>
  );
}
