import { cn } from "@/lib/utils";

/**
 * The one skeleton primitive for the whole app (DESIGN.md §3.1/§3.5).
 *
 * A quiet muted block with the standard opacity pulse — nothing else.
 * No shimmer sweeps, no gradients, no decorative motion: loading
 * states mirror the real layout geometry and stay visually calm.
 * Composite skeletons in src/components/skeletons/ are built only
 * from this primitive so the entire app pulses as one system.
 */
export function Skeleton({ className }: { className?: string }) {
  return (
    <div
      aria-hidden="true"
      className={cn("animate-pulse rounded-md bg-muted", className)}
    />
  );
}
