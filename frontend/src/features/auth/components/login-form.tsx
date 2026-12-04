"use client";

import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { loginSchema, type LoginInput } from "@/schemas/auth";
import { authService } from "@/services/auth.service";
import { ApiError } from "@/services/api-client";

/** Login form wired to the Phase 2 auth API; used by the Phase 2 login page. */
export function LoginForm() {
  const {
    register,
    handleSubmit,
    formState: { errors, isSubmitting },
  } = useForm<LoginInput>({ resolver: zodResolver(loginSchema) });

  async function onSubmit(values: LoginInput) {
    try {
      await authService.login(values);
      toast.success("Signed in");
    } catch (error) {
      toast.error(error instanceof ApiError ? error.message : "Sign-in failed");
    }
  }

  return (
    <form onSubmit={handleSubmit(onSubmit)} className="flex w-full max-w-sm flex-col gap-4" noValidate>
      <label className="flex flex-col gap-1 text-sm font-medium">
        Email
        <input
          type="email"
          autoComplete="email"
          className="h-10 rounded-md border border-input bg-background px-3 text-sm"
          {...register("email")}
        />
        {errors.email && <span className="text-sm text-destructive">{errors.email.message}</span>}
      </label>
      <label className="flex flex-col gap-1 text-sm font-medium">
        Password
        <input
          type="password"
          autoComplete="current-password"
          className="h-10 rounded-md border border-input bg-background px-3 text-sm"
          {...register("password")}
        />
        {errors.password && (
          <span className="text-sm text-destructive">{errors.password.message}</span>
        )}
      </label>
      <Button type="submit" disabled={isSubmitting}>
        {isSubmitting ? "Signing in…" : "Sign in"}
      </Button>
    </form>
  );
}
