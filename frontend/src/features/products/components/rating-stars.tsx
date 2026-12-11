import { Star, StarHalf } from "lucide-react";

import { cn } from "@/lib/utils";

/** Read-only rating summary: stars + numeric average + review count. */
export function RatingStars({
  average,
  count,
  className,
}: {
  average: number;
  count: number;
  className?: string;
}) {
  const full = Math.floor(average);
  const half = average - full >= 0.5;
  return (
    <span className={cn("inline-flex max-w-full items-center gap-1.5", className)}>
      <span
        className="inline-flex shrink-0 items-center"
        role="img"
        aria-label={`Rated ${average} out of 5`}
      >
        {Array.from({ length: 5 }, (_, i) => {
          if (i < full) {
            return (
              <Star key={i} className="h-3.5 w-3.5 fill-warning text-warning" />
            );
          }
          if (i === full && half) {
            return (
              <span key={i} className="relative inline-flex">
                <Star className="h-3.5 w-3.5 text-muted-foreground" />
                <StarHalf className="absolute inset-0 h-3.5 w-3.5 fill-warning text-warning" />
              </span>
            );
          }
          return <Star key={i} className="h-3.5 w-3.5 text-muted-foreground" />;
        })}
      </span>
      <span className="min-w-0 truncate text-xs text-muted-foreground tabular-nums">
        {count > 0 ? `${average.toFixed(1)} (${count})` : "No reviews yet"}
      </span>
    </span>
  );
}
