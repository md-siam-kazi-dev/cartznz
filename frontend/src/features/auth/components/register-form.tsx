"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { useForm, useWatch } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { Check, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { AuthDivider, GoogleButton } from "@/components/auth/google-button";
import { PasswordInput } from "@/components/auth/password-input";
import { registerSchema, type RegisterInput } from "@/schemas/auth";
import { authService } from "@/services/auth.service";
import { ApiError } from "@/lib/api-error";
import { cn } from "@/lib/utils";

const inputClass =
  "h-10 rounded-md border border-input bg-background px-3 text-sm";

/**
 * Advisory strength word — display only, never a submission rule.
 * The backend's only password rules are length 8–128 plus (in this
 * schema) confirmation matching; this hint just helps users pick a
 * better password within those bounds.
 */
function passwordStrength(password: string): "Weak" | "Fair" | "Strong" {
  let score = 0;
  if (password.length >= 8) score += 1;
  if (password.length >= 12) score += 1;
  if (/[a-z]/.test(password) && /[A-Z]/.test(password)) score += 1;
  if (/\d/.test(password)) score += 1;
  if (/[^A-Za-z0-9]/.test(password)) score += 1;
  if (score <= 2) return "Weak";
  if (score <= 3) return "Fair";
  return "Strong";
}

function ChecklistItem({ ok, label }: { ok: boolean; label: string }) {
  const Icon = ok ? Check : X;
  return (
    <li
      className={cn(
        "flex items-center gap-1.5",
        ok ? "text-success" : "text-muted-foreground",
      )}
    >
      <Icon className="h-3.5 w-3.5" aria-hidden="true" />
      <span className="text-foreground/80">{label}</span>
    </li>
  );
}

export function RegisterForm() {
  const router = useRouter();
  const queryClient = useQueryClient();
  const {
    register,
    handleSubmit,
    control,
    formState: { errors, isSubmitting },
  } = useForm<RegisterInput>({ resolver: zodResolver(registerSchema) });

  // Live cross-check, recomputed on every keystroke: the checklist and
  // the submit gate read the watched values directly (the zod refine
  // still guards submission itself).
  const password = useWatch({ control, name: "password" }) ?? "";
  const confirmPassword = useWatch({ control, name: "confirmPassword" }) ?? "";
  const lengthOk = password.length >= 8 && password.length <= 128;
  const matchOk = confirmPassword.length > 0 && confirmPassword === password;
  const passwordsValid = lengthOk && matchOk;

  async function onSubmit(values: RegisterInput) {
    try {
      const user = await authService.register(values);
      queryClient.setQueryData(["auth", "me"], user);
      toast.success(`Welcome to Cartznz, ${user.name}`);
      router.push("/");
      router.refresh();
    } catch (error) {
      toast.error(
        error instanceof ApiError ? error.message : "Registration failed",
      );
    }
  }

  return (
    <form
      onSubmit={handleSubmit(onSubmit)}
      className="flex w-full max-w-sm flex-col gap-4"
      noValidate
    >
      <GoogleButton />
      <AuthDivider />
      <label className="flex flex-col gap-1 text-sm font-medium">
        Full name
        <input
          type="text"
          autoComplete="name"
          className={inputClass}
          {...register("name")}
        />
        {errors.name && (
          <span className="text-sm text-destructive">{errors.name.message}</span>
        )}
      </label>
      <label className="flex flex-col gap-1 text-sm font-medium">
        Email
        <input
          type="email"
          autoComplete="email"
          className={inputClass}
          {...register("email")}
        />
        {errors.email && (
          <span className="text-sm text-destructive">{errors.email.message}</span>
        )}
      </label>
      <label className="flex flex-col gap-1 text-sm font-medium">
        Phone <span className="font-normal text-muted-foreground">(optional, e.g. +14155552671)</span>
        <input
          type="tel"
          autoComplete="tel"
          className={inputClass}
          {...register("phone")}
        />
        {errors.phone && (
          <span className="text-sm text-destructive">{errors.phone.message}</span>
        )}
      </label>
      <label className="flex flex-col gap-1 text-sm font-medium">
        Password
        <PasswordInput
          autoComplete="new-password"
          className={inputClass}
          {...register("password")}
        />
        {errors.password && (
          <span className="text-sm text-destructive">
            {errors.password.message}
          </span>
        )}
      </label>
      {/* Live cross-check: updates as the user types in either field. */}
      <div className="flex flex-col gap-1.5">
        <ul className="flex flex-col gap-1 text-xs">
          <ChecklistItem ok={lengthOk} label="At least 8 characters" />
          <ChecklistItem ok={matchOk} label="Passwords match" />
        </ul>
        {password.length >= 8 && (
          <p className="text-xs text-muted-foreground">
            Password strength: {passwordStrength(password)}
          </p>
        )}
      </div>
      <label className="flex flex-col gap-1 text-sm font-medium">
        Confirm password
        <PasswordInput
          autoComplete="new-password"
          className={inputClass}
          {...register("confirmPassword")}
        />
        {errors.confirmPassword && (
          <span className="text-sm text-destructive">
            {errors.confirmPassword.message}
          </span>
        )}
      </label>
      <Button type="submit" disabled={isSubmitting || !passwordsValid}>
        {isSubmitting ? "Creating account…" : "Create account"}
      </Button>
      <p className="text-center text-sm text-muted-foreground">
        Already have an account?{" "}
        <Link href="/login" className="font-medium text-foreground underline-offset-4 hover:underline">
          Sign in
        </Link>
      </p>
    </form>
  );
}
