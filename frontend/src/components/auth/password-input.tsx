"use client";

import { forwardRef, useState, type InputHTMLAttributes } from "react";
import { Eye, EyeOff } from "lucide-react";

/**
 * Password field with a show/hide eye toggle. Drop-in replacement for
 * a plain <input type="password">: it accepts (and forwards) the same
 * props the auth forms pass to their inputs — including the
 * react-hook-form `register()` spread and its ref.
 *
 * The input keeps the caller's className untouched and gains `w-full
 * pr-10` by plain concatenation (not the tw-merge `cn` helper, which
 * would drop the caller's `px-3` as a "conflicting" class — Tailwind's
 * own stylesheet order makes pr-* win over px-* for the right edge).
 * `w-full` matters: the callers' input classes carry no width, relying
 * on flex stretch — but inside this wrapper the input is no longer a
 * flex item, so without w-full it shrinks to its intrinsic width and
 * the eye button (anchored to the wrapper) lands outside the box.
 */
type PasswordInputProps = Omit<InputHTMLAttributes<HTMLInputElement>, "type">;

export const PasswordInput = forwardRef<HTMLInputElement, PasswordInputProps>(
  function PasswordInput({ className, ...props }, ref) {
    const [visible, setVisible] = useState(false);
    const Icon = visible ? EyeOff : Eye;

    return (
      <div className="relative w-full">
        <input
          ref={ref}
          type={visible ? "text" : "password"}
          className={`${className ?? ""} w-full pr-10`.trim()}
          {...props}
        />
        <button
          type="button"
          tabIndex={-1}
          aria-label={visible ? "Hide password" : "Show password"}
          onClick={() => setVisible((v) => !v)}
          className="absolute right-2 top-1/2 -translate-y-1/2 rounded-sm p-1 hover:bg-accent"
        >
          <Icon className="h-4 w-4 text-muted-foreground" />
        </button>
      </div>
    );
  },
);
