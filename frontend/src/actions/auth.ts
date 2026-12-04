"use server";

/**
 * Auth Server Actions. The browser invokes these instead of calling the
 * Rust backend directly; the backend's HttpOnly auth cookies are set on
 * the response by the server-only backend client (src/server/backend.ts),
 * which propagates the backend's Set-Cookie headers via next/headers.
 */
import { backend, runAction } from "@/server/backend";
import type {
  ChangePasswordInput,
  ForgotPasswordInput,
  LoginInput,
  RegisterInput,
  ResetPasswordInput,
} from "@/schemas/auth";
import type { User } from "@/types/user";

export async function registerAction(input: RegisterInput) {
  return runAction(() =>
    backend.post<User>("/auth/register", {
      name: input.name,
      email: input.email,
      password: input.password,
      phone: input.phone ? input.phone : undefined,
    }),
  );
}

export async function loginAction(input: LoginInput) {
  return runAction(() =>
    backend.post<User>("/auth/login", {
      email: input.email,
      password: input.password,
    }),
  );
}

export async function logoutAction() {
  return runAction(() => backend.post<null>("/auth/logout"));
}

export async function refreshAction() {
  return runAction(() => backend.post<null>("/auth/refresh"));
}

export async function meAction() {
  return runAction(() => backend.get<User>("/auth/me"));
}

export async function forgotPasswordAction(input: ForgotPasswordInput) {
  return runAction(() => backend.post<null>("/auth/forgot-password", input));
}

export async function resetPasswordAction(
  token: string,
  input: ResetPasswordInput,
) {
  return runAction(() =>
    backend.post<null>("/auth/reset-password", {
      token,
      new_password: input.password,
    }),
  );
}

export async function changePasswordAction(input: ChangePasswordInput) {
  return runAction(() =>
    backend.patch<null>("/auth/change-password", {
      current_password: input.currentPassword,
      new_password: input.newPassword,
    }),
  );
}
