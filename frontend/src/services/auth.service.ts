import { apiClient } from "@/services/api-client";
import type {
  ChangePasswordInput,
  ForgotPasswordInput,
  LoginInput,
  RegisterInput,
  ResetPasswordInput,
} from "@/schemas/auth";
import type { User } from "@/types/user";

/** Auth endpoints — PRD section 9.1, implemented in Phase 2. */
export const authService = {
  register: (input: RegisterInput) =>
    apiClient.post<User>("/auth/register", {
      name: input.name,
      email: input.email,
      password: input.password,
      phone: input.phone ? input.phone : undefined,
    }),
  login: (input: LoginInput) =>
    apiClient.post<User>("/auth/login", {
      email: input.email,
      password: input.password,
    }),
  logout: () => apiClient.post<null>("/auth/logout"),
  refresh: () => apiClient.post<null>("/auth/refresh"),
  me: () => apiClient.get<User>("/auth/me"),
  forgotPassword: (input: ForgotPasswordInput) =>
    apiClient.post<null>("/auth/forgot-password", input),
  resetPassword: (token: string, input: ResetPasswordInput) =>
    apiClient.post<null>("/auth/reset-password", {
      token,
      new_password: input.password,
    }),
  changePassword: (input: ChangePasswordInput) =>
    apiClient.patch<null>("/auth/change-password", {
      current_password: input.currentPassword,
      new_password: input.newPassword,
    }),
};
