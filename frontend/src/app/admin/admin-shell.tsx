"use client";

import { Suspense, useState } from "react";
import Link from "next/link";
import { usePathname } from "next/navigation";
import {
  ArrowLeft,
  BarChart3,
  Boxes,
  Download,
  FolderTree,
  Hash,
  LayoutDashboard,
  Menu,
  MessageSquareText,
  Newspaper,
  Package,
  Settings,
  ShoppingCart,
  Tags,
  TicketPercent,
  Users,
  X,
} from "lucide-react";

import { ThemeToggle } from "@/components/shared/theme-toggle";
import { useCurrentUser } from "@/hooks/use-current-user";
import { cn } from "@/lib/utils";

/**
 * Admin shell (DESIGN.md section 14). Route access is enforced
 * server-side by src/app/admin/layout.tsx (role gate: admins only,
 * everyone else is redirected); every admin API call is independently
 * authorized by the Rust backend (403 for non-admins).
 *
 * Deliberately plain operations-tool styling: neutral palette,
 * borders instead of shadows, no gradients or decorative elements.
 */

interface NavItem {
  href: string;
  label: string;
  icon: React.ComponentType<{ className?: string }>;
  disabledNote?: string;
}

const SECTIONS: { title: string; items: NavItem[] }[] = [
  {
    title: "General",
    items: [{ href: "/admin", label: "Overview", icon: LayoutDashboard }],
  },
  {
    title: "Catalog",
    items: [
      { href: "/admin/products", label: "Products", icon: Package },
      { href: "/admin/categories", label: "Categories", icon: Tags },
      { href: "/admin/inventory", label: "Inventory", icon: Boxes },
      { href: "/admin/cj-import", label: "CJ Import", icon: Download },
    ],
  },
  {
    title: "Content",
    items: [
      { href: "/admin/blog", label: "Blog Posts", icon: Newspaper },
      { href: "/admin/blog/categories", label: "Blog Categories", icon: FolderTree },
      { href: "/admin/blog/tags", label: "Blog Tags", icon: Hash },
    ],
  },
  {
    title: "Sales",
    items: [
      { href: "/admin/orders", label: "Orders", icon: ShoppingCart },
      { href: "/admin/customers", label: "Customers", icon: Users },
      { href: "/admin/reviews", label: "Reviews", icon: MessageSquareText },
      { href: "/admin/coupons", label: "Coupons", icon: TicketPercent },
    ],
  },
  {
    title: "Insights",
    items: [
      { href: "/admin/analytics", label: "Analytics", icon: BarChart3 },
    ],
  },
  {
    title: "Configuration",
    items: [
      { href: "/admin/settings", label: "Store Settings", icon: Settings },
    ],
  },
];

function isActive(pathname: string, href: string): boolean {
  if (href === "/admin") return pathname === "/admin";
  return pathname === href || pathname.startsWith(`${href}/`);
}

function SidebarNavWithPath({
  onNavigate,
}: {
  onNavigate?: () => void;
}) {
  const pathname = usePathname();
  return <SidebarNav pathname={pathname} onNavigate={onNavigate} />;
}

/** `usePathname` needs a Suspense boundary during prerendering. */
function SidebarNavBoundary({ onNavigate }: { onNavigate?: () => void }) {
  return (
    <Suspense fallback={<SidebarNav pathname="" />}>
      <SidebarNavWithPath onNavigate={onNavigate} />
    </Suspense>
  );
}

function SidebarNav({
  pathname,
  onNavigate,
}: {
  pathname: string;
  onNavigate?: () => void;
}) {
  return (
    <nav className="flex flex-col gap-6" aria-label="Admin">
      {SECTIONS.map((section) => (
        <div key={section.title}>
          <p className="px-3 pb-2 text-xs font-semibold uppercase tracking-widest text-muted-foreground">
            {section.title}
          </p>
          <ul className="flex flex-col gap-0.5">
            {section.items.map((item) => {
              const Icon = item.icon;
              if (item.disabledNote) {
                return (
                  <li key={item.href}>
                    <span
                      aria-disabled="true"
                      title={`Available in ${item.disabledNote}`}
                      className="flex cursor-not-allowed items-center gap-2.5 rounded-md px-3 py-2 text-sm text-muted-foreground/60"
                    >
                      <Icon className="size-4" />
                      {item.label}
                      <span className="ml-auto text-xs">{item.disabledNote}</span>
                    </span>
                  </li>
                );
              }
              const active = isActive(pathname, item.href);
              return (
                <li key={item.href}>
                  <Link
                    href={item.href}
                    onClick={onNavigate}
                    aria-current={active ? "page" : undefined}
                    className={cn(
                      "flex items-center gap-2.5 rounded-md px-3 py-2 text-sm",
                      active
                        ? "bg-accent font-medium text-accent-foreground"
                        : "text-muted-foreground hover:bg-accent/60 hover:text-foreground",
                    )}
                  >
                    <Icon className="size-4" />
                    {item.label}
                  </Link>
                </li>
              );
            })}
          </ul>
        </div>
      ))}
    </nav>
  );
}

export default function AdminShell({
  children,
}: {
  children: React.ReactNode;
}) {
  const [drawerOpen, setDrawerOpen] = useState(false);
  const { data: user } = useCurrentUser();

  return (
    <div className="flex min-h-screen flex-col bg-background">
      <header className="sticky top-0 z-30 border-b border-border bg-background">
        <div className="flex h-14 items-center gap-3 px-4 lg:px-6">
          <button
            type="button"
            className="inline-flex size-9 items-center justify-center rounded-md border border-border lg:hidden"
            aria-label="Open admin menu"
            onClick={() => setDrawerOpen(true)}
          >
            <Menu className="size-4" />
          </button>
          <Link href="/admin" className="text-base font-semibold tracking-tight">
            Cartznz Admin
          </Link>
          <div className="ml-auto flex items-center gap-4">
            <ThemeToggle />
            <Link
              href="/"
              className="inline-flex items-center gap-1.5 text-sm text-muted-foreground hover:text-foreground"
            >
              <ArrowLeft className="size-4" />
              Back to store
            </Link>
            <span className="hidden text-sm text-muted-foreground sm:block">
              {user ? (
                <>
                  Signed in as{" "}
                  <span className="font-medium text-foreground">{user.name}</span>
                </>
              ) : (
                "Admin"
              )}
            </span>
          </div>
        </div>
      </header>

      <div className="flex flex-1 items-start">
        <aside className="sticky top-14 hidden h-[calc(100vh-3.5rem)] w-60 shrink-0 overflow-y-auto border-r border-border px-3 py-6 lg:block">
          <SidebarNavBoundary />
        </aside>

        {drawerOpen && (
          <div className="fixed inset-0 z-40 lg:hidden">
            <div
              className="absolute inset-0 bg-black/40"
              onClick={() => setDrawerOpen(false)}
              aria-hidden="true"
            />
            <div className="absolute inset-y-0 left-0 w-64 overflow-y-auto border-r border-border bg-background px-3 py-4">
              <div className="mb-4 flex items-center justify-between px-3">
                <span className="text-sm font-semibold">Menu</span>
                <button
                  type="button"
                  className="inline-flex size-8 items-center justify-center rounded-md border border-border"
                  aria-label="Close admin menu"
                  onClick={() => setDrawerOpen(false)}
                >
                  <X className="size-4" />
                </button>
              </div>
              <SidebarNavBoundary onNavigate={() => setDrawerOpen(false)} />
            </div>
          </div>
        )}

        <main className="min-w-0 flex-1 px-4 py-6 lg:px-8 lg:py-8">
          {children}
        </main>
      </div>
    </div>
  );
}
