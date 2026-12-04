"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { useForm } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { registerSchema, type RegisterInput } from "@/schemas/auth";
import { authService } from "@/services/auth.service";
import { ApiError } from "@/services/api-client";

const inputClass =
  "h-10 rounded-md border border-input bg-background px-3 text-sm";

export function RegisterForm() {
  const router = useRouter();
  const queryClient = useQueryClient();
  const {
    register,
    handleSubmit,
    formState: { errors, isSubmitting },
  } = useForm<RegisterInput>({ resolver: zodResolver(registerSchema) });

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
        <input
          type="password"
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
        Confirm password
        <input
          type="password"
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
