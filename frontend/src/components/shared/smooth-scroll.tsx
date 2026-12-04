"use client";

import { useEffect } from "react";
import Lenis from "lenis";

/**
 * Lenis smooth scrolling for the storefront (admin keeps native
 * scroll — dashboards should feel instant). Mounted by the
 * (storefront) layout. Respects prefers-reduced-motion: visitors who
 * ask for reduced motion get plain native scrolling.
 */
export function SmoothScroll() {
  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) {
      return;
    }

    const lenis = new Lenis({
      lerp: 0.1,
      // In-page anchors (e.g. the hero's "Explore categories") glide
      // instead of jumping; the offset clears the sticky header.
      anchors: { offset: -72 },
    });

    let rafId = 0;
    function raf(time: number) {
      lenis.raf(time);
      rafId = requestAnimationFrame(raf);
    }
    rafId = requestAnimationFrame(raf);

    return () => {
      cancelAnimationFrame(rafId);
      lenis.destroy();
    };
  }, []);

  return null;
}
