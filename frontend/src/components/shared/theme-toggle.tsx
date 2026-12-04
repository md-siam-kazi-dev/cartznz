"use client";

import { Moon, Sun } from "lucide-react";
import { useTheme } from "next-themes";

/**
 * Dark/light theme toggle. The dark palette itself lives in
 * globals.css (the `.dark` token block, DESIGN.md sections 3/26);
 * next-themes only flips the `dark` class on <html> and persists the
 * choice. Both icons are always rendered and CSS (the `dark:` variant)
 * shows the right one, so there is no hydration mismatch, no icon
 * flash, and the button size never changes.
 */
export function ThemeToggle() {
  const { resolvedTheme, setTheme } = useTheme();

  return (
    <button
      type="button"
      onClick={() => setTheme(resolvedTheme === "dark" ? "light" : "dark")}
      className="inline-flex size-9 items-center justify-center rounded-md text-foreground transition-colors hover:bg-accent hover:text-accent-foreground"
      aria-label="Toggle dark theme"
      title="Toggle dark theme"
    >
      <Sun className="size-5 dark:hidden" />
      <Moon className="hidden size-5 dark:block" />
    </button>
  );
}
