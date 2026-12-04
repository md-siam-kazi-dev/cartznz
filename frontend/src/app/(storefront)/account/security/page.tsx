"use client";

import { zodResolver } from "@hookform/resolvers/zod";
import { useMutation } from "@tanstack/react-query";
import { useForm } from "react-hook-form";
import { toast } from "sonner";
import type { z } from "zod";

import { Button } from "@/components/ui/button";
import { PasswordInput } from "@/components/auth/password-input";
import { ApiError } from "@/lib/api-error";
import { authService } from "@/services/auth.service";
import { changePasswordSchema } from "@/schemas/auth";

type Values = z.infer<typeof changePasswordSchema>;

const inputCls =
  "h-10 w-full rounded-md border border-input bg-background px-3 text-sm";

export default function AccountSecurityPage() {
  const form = useForm<Values>({ resolver: zodResolver(changePasswordSchema) });

  const mutation = useMutation({
    mutationFn: (values: Values) => authService.changePassword(values),
    onSuccess: () => {
      toast.success("Password changed");
      form.reset();
    },
    onError: (err) =>
      toast.error(err instanceof ApiError ? err.message : "Could not change your password"),
  });

  return (
    <div className="flex max-w-md flex-col gap-5">
      <div>
        <h2 className="text-2xl font-semibold tracking-tight">Security</h2>
        <p className="text-sm text-muted-foreground">
          Changing your password signs out your other sessions.
        </p>
      </div>
      <form
        onSubmit={form.handleSubmit((v) => mutation.mutate(v))}
        className="flex flex-col gap-3"
      >
        <label className="flex flex-col gap-1 text-sm font-medium">
          Current password
          <PasswordInput
            className={inputCls}
            autoComplete="current-password"
            {...form.register("currentPassword")}
          />
          {form.formState.errors.currentPassword && (
            <span className="text-destructive">
              {form.formState.errors.currentPassword.message}
            </span>
          )}
        </label>
        <label className="flex flex-col gap-1 text-sm font-medium">
          New password
          <PasswordInput
            className={inputCls}
            autoComplete="new-password"
            {...form.register("newPassword")}
          />
          {form.formState.errors.newPassword && (
            <span className="text-destructive">
              {form.formState.errors.newPassword.message}
            </span>
          )}
        </label>
        <label className="flex flex-col gap-1 text-sm font-medium">
          Confirm new password
          <PasswordInput
            className={inputCls}
            autoComplete="new-password"
            {...form.register("confirmPassword")}
          />
          {form.formState.errors.confirmPassword && (
            <span className="text-destructive">
              {form.formState.errors.confirmPassword.message}
            </span>
          )}
        </label>
        <Button type="submit" disabled={mutation.isPending} className="self-start">
          {mutation.isPending ? "Saving…" : "Change password"}
        </Button>
      </form>
    </div>
  );
}
