import { Suspense } from "react";
import type { Metadata } from "next";
import { connection } from "next/server";

import { Container } from "@/components/shared/container";

// TEMPORARY hydration bisect page — delete after diagnosis.
export const metadata: Metadata = {
  title: "Perf test F",
  robots: { index: false, follow: false },
};

async function StreamedText() {
  await connection();
  await new Promise((r) => setTimeout(r, 300));
  return (
    <div className="grid grid-cols-2 gap-4">
      {Array.from({ length: 8 }, (_, i) => (
        <div key={i} className="rounded-xl border border-border p-4">
          <h2 className="font-semibold">Item {i + 1}</h2>
          <p className="text-sm text-muted-foreground">Streamed plain content.</p>
        </div>
      ))}
    </div>
  );
}

export default function PerfTestF() {
  return (
    <main className="flex flex-1 flex-col">
      <section className="py-12">
        <Container>
          <h1 className="mb-6 text-4xl font-bold">Perf test F</h1>
          <Suspense fallback={<div className="h-96 animate-pulse bg-muted" />}>
            <StreamedText />
          </Suspense>
        </Container>
      </section>
    </main>
  );
}
