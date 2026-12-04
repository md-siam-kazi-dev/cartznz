"use client";

import { useSyncExternalStore, type ReactNode } from "react";
import { ReactLenis } from "lenis/react";

const REDUCED_MOTION_QUERY = "(prefers-reduced-motion: reduce)";

function subscribeToReducedMotion(onChange: () => void) {
  const mq = window.matchMedia(REDUCED_MOTION_QUERY);
  mq.addEventListener("change", onChange);
  return () => mq.removeEventListener("change", onChange);
}

function getReducedMotionSnapshot() {
  return window.matchMedia(REDUCED_MOTION_QUERY).matches;
}

/**
 * Lenis smooth scrolling for the storefront, via the official React
 * integration (lenis/react) with autoRaf — the earlier hand-rolled
 * useEffect + requestAnimationFrame setup never actually engaged on
 * the live site (scrolling stayed instant), so this replaces it with
 * the library's own root component and its companion CSS (imported
 * in globals.css). Admin keeps native scroll. Visitors with
 * prefers-reduced-motion get native scrolling too.
 */
export function SmoothScroll({ children }: { children: ReactNode }) {
  const reducedMotion = useSyncExternalStore(
    subscribeToReducedMotion,
    getReducedMotionSnapshot,
    () => false,
  );

  if (reducedMotion) {
    return <>{children}</>;
  }

  return (
    <ReactLenis
      root
      options={{
        lerp: 0.1,
        autoRaf: true,
        // Glide in-page anchors (e.g. "Explore categories") instead
        // of jumping; sections carry scroll-mt so they land clear of
        // the sticky header.
        anchors: true,
      }}
    >
      {children}
    </ReactLenis>
  );
}
