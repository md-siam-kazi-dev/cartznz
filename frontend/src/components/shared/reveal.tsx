"use client";

import { useEffect, useRef, type ReactNode } from "react";

import { cn } from "@/lib/utils";

/**
 * Scroll-reveal wrapper: content fades in and rises a short distance
 * the first time it enters the viewport, then stays. Deliberately
 * restrained — a 14px rise over 0.55s on an ease-out curve, no
 * bounce, no scale tricks — so the store still feels like a store,
 * not a landing-page template. `delay` staggers siblings (grids pass
 * a small per-index delay).
 *
 * CSS-driven (classes in globals.css) instead of framer-motion:
 * the server and client render identical markup, prefers-reduced-
 * motion is handled by a media query, and the homepage no longer
 * ships an animation library for a fade. A <noscript> override in
 * the root layout keeps content visible without JavaScript.
 */
export function Reveal({
  children,
  delay = 0,
  className,
  immediate = false,
}: {
  children: ReactNode;
  delay?: number;
  className?: string;
  /**
   * Above-the-fold content: animate with a CSS keyframe on parse
   * instead of waiting for hydration + IntersectionObserver, so the
   * LCP element is never held invisible by JavaScript.
   */
  immediate?: boolean;
}) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (immediate) return;
    const el = ref.current;
    if (!el) return;
    const io = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            el.classList.add("reveal-in");
            io.disconnect();
          }
        }
      },
      { rootMargin: "-40px" },
    );
    io.observe(el);
    return () => io.disconnect();
  }, [immediate]);

  if (immediate) {
    return (
      <div
        className={cn("reveal-immediate", className)}
        style={delay ? { animationDelay: `${delay}s` } : undefined}
      >
        {children}
      </div>
    );
  }

  return (
    <div
      ref={ref}
      className={cn("reveal", className)}
      style={delay ? { transitionDelay: `${delay}s` } : undefined}
    >
      {children}
    </div>
  );
}
