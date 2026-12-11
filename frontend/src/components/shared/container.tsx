import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

export function Container({
  children,
  className,
  as: Tag = "div",
}: {
  children: ReactNode;
  className?: string;
  /** Render as <main> on pages that have no other main landmark. */
  as?: "div" | "main";
}) {
  return (
    <Tag className={cn("mx-auto w-full max-w-[1440px] px-4 md:px-6", className)}>
      {children}
    </Tag>
  );
}
