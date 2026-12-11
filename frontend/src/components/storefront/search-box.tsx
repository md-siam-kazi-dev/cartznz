"use client";

import { useState, useSyncExternalStore } from "react";
import { useRouter } from "next/navigation";
import { Search } from "lucide-react";

import { cn } from "@/lib/utils";

/**
 * Header search: navigates to the listing page with `?q=` set.
 * Visibility/width are the caller's job (desktop row vs mobile row).
 *
 * The initial value is read from the URL after mount instead of
 * useSearchParams: that hook forces a Suspense/CSR bailout for the
 * whole header on static pages, while the search box itself can
 * server-render identically everywhere.
 */
export function SearchBox({ className }: { className?: string }) {
  const router = useRouter();
  const urlQuery = useSyncExternalStore(
    () => () => {},
    () => new URLSearchParams(window.location.search).get("q") ?? "",
    () => "",
  );
  const [edited, setEdited] = useState<string | null>(null);
  const value = edited ?? urlQuery;
  const setValue = setEdited;

  function onSubmit(event: React.FormEvent) {
    event.preventDefault();
    const q = value.trim();
    router.push(q ? `/products?q=${encodeURIComponent(q)}` : "/products");
  }

  return (
    <form
      onSubmit={onSubmit}
      role="search"
      className={cn("relative min-w-0 flex-1", className)}
    >
      <Search className="pointer-events-none absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
      <input
        type="search"
        value={value}
        onChange={(e) => setValue(e.target.value)}
        placeholder="Search products…"
        aria-label="Search products"
        className="h-10 w-full rounded-md border border-input bg-background pl-9 pr-3 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring"
      />
    </form>
  );
}
