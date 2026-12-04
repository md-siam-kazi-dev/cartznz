import { ApiError } from "@/services/api-client";

/** Human-readable admin API errors: a 403 means the signed-in user is
 *  not an admin (or nobody is signed in) — say so honestly. */
export function adminErrorMessage(error: unknown): string {
  if (error instanceof ApiError) {
    if (error.status === 403) {
      return "Admin access required. You are signed in, but not as an admin.";
    }
    if (error.status === 401) {
      return "You need to sign in as an admin to use this page.";
    }
    return error.message;
  }
  return "The store API is unreachable right now. Please try again shortly.";
}
