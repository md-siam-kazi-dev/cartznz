import {
  changePasswordAction,
  forgotPasswordAction,
  loginAction,
  logoutAction,
  meAction,
  refreshAction,
  registerAction,
  resetPasswordAction,
} from "@/actions/auth";
import { unwrap } from "@/lib/api-error";
import type {
  ChangePasswordInput,
  ForgotPasswordInput,
  LoginInput,
  RegisterInput,
  ResetPasswordInput,
} from "@/schemas/auth";

/**
 * Auth service — thin client-side facade over the auth Server Actions
 * (src/actions/auth.ts). The browser never calls the backend directly;
 * actions talk to it server-side and this layer unwraps their results
 * into the throw-on-error shape callers have always used.
 * Auth endpoints — PRD section 9.1, implemented in Phase 2.
 */
export const authService = {
  register: async (input: RegisterInput) => unwrap(await registerAction(input)),
  login: async (input: LoginInput) => unwrap(await loginAction(input)),
  logout: async () => unwrap(await logoutAction()),
  refresh: async () => unwrap(await refreshAction()),
  me: async () => unwrap(await meAction()),
  forgotPassword: async (input: ForgotPasswordInput) =>
    unwrap(await forgotPasswordAction(input)),
  resetPassword: async (token: string, input: ResetPasswordInput) =>
    unwrap(await resetPasswordAction(token, input)),
  changePassword: async (input: ChangePasswordInput) =>
    unwrap(await changePasswordAction(input)),
};
