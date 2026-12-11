import type { ReactNode } from "react";

export function EmptyState({
  title,
  description,
  action,
  headingLevel = 3,
}: {
  title: string;
  description?: string;
  action?: ReactNode;
  /** Match the surrounding heading order (default h3, under a section h2). */
  headingLevel?: 2 | 3;
}) {
  const Heading = headingLevel === 2 ? "h2" : "h3";
  return (
    <div className="flex flex-col items-center justify-center gap-2 rounded-lg border border-border px-6 py-12 text-center">
      <Heading className="text-base font-semibold">{title}</Heading>
      {description && (
        <p className="max-w-sm text-sm text-muted-foreground">{description}</p>
      )}
      {action}
    </div>
  );
}
