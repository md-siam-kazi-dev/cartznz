import { formatUsd } from "@/lib/utils";
import { cn } from "@/lib/utils";

/** Prices are always USD; amounts are integer cents. */
export function PriceDisplay({
  cents,
  compareAtCents,
  className,
}: {
  cents: number;
  compareAtCents?: number | null;
  className?: string;
}) {
  return (
    <span className={cn("inline-flex flex-wrap items-baseline gap-x-2 gap-y-0.5", className)}>
      <span className="font-semibold tabular-nums">{formatUsd(cents)}</span>
      {compareAtCents != null && compareAtCents > cents && (
        <span className="text-sm text-muted-foreground line-through tabular-nums">
          {formatUsd(compareAtCents)}
        </span>
      )}
    </span>
  );
}
