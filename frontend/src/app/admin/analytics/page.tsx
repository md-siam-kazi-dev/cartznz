import { Suspense } from "react";

import { AnalyticsClient } from "./analytics-client";
import { AnalyticsSkeleton } from "@/components/skeletons/admin-skeletons";

/**
 * The analytics client computes its default date range from the
 * current time, which Next.js Cache Components requires to happen
 * inside a Suspense boundary (streamed, not prerendered).
 */
export default function AdminAnalyticsPage() {
  return (
    <Suspense
      fallback={<AnalyticsSkeleton />}
    >
      <AnalyticsClient />
    </Suspense>
  );
}
