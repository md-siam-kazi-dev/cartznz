"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { PasswordInput } from "@/components/auth/password-input";
import {
  resetPasswordSchema,
  type ResetPasswordInput,
} from "@/schemas/auth";
import { authService } from "@/services/auth.service";
import { ApiError } from "@/lib/api-error";

const inputClass =
  "h-10 rounded-md border border-input bg-background px-3 text-sm";

export function ResetPasswordForm({ token }: { token: string | null }) {
  const router = useRouter();
  const {
    register,
    handleSubmit,
    formState: { errors, isSubmitting },
  } = useForm<ResetPasswordInput>({
    resolver: zodResolver(resetPasswordSchema),
  });

  if (!token) {
    return (
      <div className="flex w-full max-w-sm flex-col gap-4 text-center">
        <p className="text-sm text-destructive">
          This reset link is missing its token. Request a new one.
        </p>
        <Link href="/forgot-password" className="text-sm font-medium underline-offset-4 hover:underline">
          Request a new reset link
        </Link>
      </div>
    );
  }

  async function onSubmit(values: ResetPasswordInput) {
    try {
      await authService.resetPassword(token as string, values);
      toast.success("Password reset — sign in with your new password");
      router.push("/login");
    } catch (error) {
      toast.error(
        error instanceof ApiError
          ? error.message
          : "Reset failed — the link may have expired",
      );
    }
  }

  return (
    <form
      onSubmit={handleSubmit(onSubmit)}
      className="flex w-full max-w-sm flex-col gap-4"
      noValidate
    >
      <label className="flex flex-col gap-1 text-sm font-medium">
        New password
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
      <label className="flex flex-col gap-1 text-sm font-medium">
        Confirm new password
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
      <Button type="submit" disabled={isSubmitting}>
        {isSubmitting ? "Resetting…" : "Reset password"}
      </Button>
    </form>
  );
}
