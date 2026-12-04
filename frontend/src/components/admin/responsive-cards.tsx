import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

/**
 * Mobile card equivalents for the admin tables. On small screens a
 * wide table is unusable, so each admin page renders one AdminCard
 * per row inside a MobileCardList (visible below md) next to the
 * real table (visible from md up). Same data, same badges, same
 * actions — only the layout changes. These components are hook-free
 * so server and client pages can both use them.
 */

export function AdminCard({
  children,
  className,
}: {
  children: ReactNode;
  className?: string;
}) {
  return (
    <div
      className={cn(
        "flex flex-col gap-3 rounded-xl border border-border bg-card p-4",
        className,
      )}
    >
      {children}
    </div>
  );
}

export function AdminCardHeader({
  title,
  badge,
}: {
  title: ReactNode;
  badge?: ReactNode;
}) {
  return (
    <div className="flex items-start justify-between gap-3">
      <span className="min-w-0 break-words font-medium">{title}</span>
      {badge != null && <span className="shrink-0">{badge}</span>}
    </div>
  );
}

export function AdminCardRow({
  label,
  children,
}: {
  label: string;
  children: ReactNode;
}) {
  return (
    <div className="flex items-baseline justify-between gap-4 text-sm">
      <span className="shrink-0 text-muted-foreground">{label}</span>
      <span className="min-w-0 break-words text-right font-medium">
        {children}
      </span>
    </div>
  );
}

export function AdminCardActions({ children }: { children: ReactNode }) {
  return (
    <div className="flex flex-wrap items-center gap-2 border-t border-border pt-3">
      {children}
    </div>
  );
}

export function MobileCardList({ children }: { children: ReactNode }) {
  return <div className="flex flex-col gap-3 md:hidden">{children}</div>;
}
