import type { ReactNode } from "react";

import { Container } from "@/components/shared/container";

/** Simple, minimal, centered shell for the auth pages (DESIGN.md §13). */
export default function AuthLayout({ children }: { children: ReactNode }) {
  return (
    <>
      <main className="flex flex-1 flex-col">
        <Container className="flex flex-1 flex-col items-center justify-center gap-6 py-16">
          {children}
        </Container>
      </main>
    </>
  );
}
