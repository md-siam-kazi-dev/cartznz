"use client";

import type { ReactNode } from "react";
import { motion } from "framer-motion";

/**
 * Scroll-reveal wrapper: content fades in and rises a short distance
 * the first time it enters the viewport, then stays. Deliberately
 * restrained — a 14px rise over 0.55s on an ease-out curve, no
 * bounce, no scale tricks — so the store still feels like a store,
 * not a landing-page template. `delay` staggers siblings (grids pass
 * a small per-index delay). MotionConfig reducedMotion="user" (set
 * in Providers) turns the movement off for visitors who ask for it.
 */
export function Reveal({
  children,
  delay = 0,
  className,
}: {
  children: ReactNode;
  delay?: number;
  className?: string;
}) {
  return (
    <motion.div
      className={className}
      initial={{ opacity: 0, y: 14 }}
      whileInView={{ opacity: 1, y: 0 }}
      viewport={{ once: true, margin: "-40px" }}
      transition={{ duration: 0.55, delay, ease: [0.22, 1, 0.36, 1] }}
    >
      {children}
    </motion.div>
  );
}
