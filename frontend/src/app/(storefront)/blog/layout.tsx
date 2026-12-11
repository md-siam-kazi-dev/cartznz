import type { ReactNode } from "react";

/** Blog pages get their main landmark here (they render Containers). */
export default function BlogLayout({ children }: { children: ReactNode }) {
  return <main className="flex-1">{children}</main>;
}
