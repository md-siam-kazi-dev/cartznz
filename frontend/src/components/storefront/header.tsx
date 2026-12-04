"use client";

import Link from "next/link";
import { ShoppingCart } from "lucide-react";

import { Container } from "@/components/shared/container";
import { useCartCount } from "@/stores/cart-store";

export function Header() {
  const count = useCartCount();

  return (
    <header className="border-b border-border">
      <Container className="flex h-16 items-center justify-between">
        <Link href="/" className="text-lg font-bold tracking-tight">
          CARTZNZ
        </Link>
        <nav className="flex items-center gap-4">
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
