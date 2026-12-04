import { apiClient } from "@/services/api-client";
import type { LoginInput, RegisterInput } from "@/schemas/auth";
import type { User } from "@/types/user";

/** Auth endpoints — PRD section 9.1. Implemented in Phase 2. */
export const authService = {
  register: (input: RegisterInput) =>
    apiClient.post<User>("/auth/register", {
      name: input.name,
      email: input.email,
      password: input.password,
    }),
  login: (input: LoginInput) => apiClient.post<User>("/auth/login", input),
  logout: () => apiClient.post<null>("/auth/logout"),
  refresh: () => apiClient.post<null>("/auth/refresh"),
  me: () => apiClient.get<User>("/auth/me"),
};
