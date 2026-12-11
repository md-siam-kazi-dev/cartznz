"use client";

import { useSyncExternalStore } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { AuthDivider, GoogleButton } from "@/components/auth/google-button";
import { PasswordInput } from "@/components/auth/password-input";
import { loginSchema, type LoginInput } from "@/schemas/auth";
import { authService } from "@/services/auth.service";
import { ApiError } from "@/lib/api-error";

const inputClass =
  "h-10 rounded-md border border-input bg-background px-3 text-sm";

/** Friendly explanations for the ?error= codes the Google OAuth
 *  callback redirects back with. */
const GOOGLE_ERROR_MESSAGES: Record<string, string> = {
  google_not_configured:
    "Google sign-in isn't set up yet. Please use your email and password.",
  google_failed:
    "Google sign-in didn't work. Please try again or use your email.",
  account_blocked: "This account has been blocked. Please contact support.",
};

export function LoginForm() {
  const router = useRouter();
  // Read ?error= / ?next= after mount instead of useSearchParams,
  // which forces a Suspense/CSR bailout for the whole form.
  const search = useSyncExternalStore(
    () => () => {},
    () => window.location.search,
    () => "",
  );
  const searchParams = new URLSearchParams(search);
  // Only honor same-site relative return paths.
  const googleError = GOOGLE_ERROR_MESSAGES[searchParams.get("error") ?? ""];
  const nextParam = searchParams.get("next");
  const nextPath =
    nextParam && nextParam.startsWith("/") && !nextParam.startsWith("//")
      ? nextParam
      : "/";
  const queryClient = useQueryClient();
  const {
    register,
    handleSubmit,
    formState: { errors, isSubmitting },
  } = useForm<LoginInput>({ resolver: zodResolver(loginSchema) });

  async function onSubmit(values: LoginInput) {
    try {
      const user = await authService.login(values);
      queryClient.setQueryData(["auth", "me"], user);
      toast.success(`Welcome back, ${user.name}`);
      router.push(nextPath);
      router.refresh();
    } catch (error) {
      toast.error(
        error instanceof ApiError ? error.message : "Sign-in failed",
      );
    }
  }

  return (
    <form
      onSubmit={handleSubmit(onSubmit)}
      className="flex w-full max-w-sm flex-col gap-4"
      noValidate
    >
      {googleError && (
        <p
          role="alert"
          className="rounded-md border border-destructive/40 bg-destructive/5 px-3 py-2 text-sm text-destructive"
        >
          {googleError}
        </p>
      )}
      <GoogleButton />
      <AuthDivider />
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
        Password
        <PasswordInput
          autoComplete="current-password"
          className={inputClass}
          {...register("password")}
        />
        {errors.password && (
          <span className="text-sm text-destructive">
            {errors.password.message}
          </span>
        )}
      </label>
      <Button type="submit" disabled={isSubmitting}>
        {isSubmitting ? "Signing in…" : "Sign in"}
      </Button>
      <div className="flex items-center justify-between text-sm">
        <Link href="/forgot-password" className="text-muted-foreground underline-offset-4 hover:underline">
          Forgot password?
        </Link>
        <Link href="/register" className="font-medium underline-offset-4 hover:underline">
          Create account
        </Link>
      </div>
    </form>
  );
}
