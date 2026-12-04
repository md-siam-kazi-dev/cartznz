import type { ApiErrorBody, ApiSuccess } from "@/types/api";

export const API_BASE_URL =
  process.env.NEXT_PUBLIC_API_URL ?? "http://localhost:8080/api/v1";

export class ApiError extends Error {
  readonly status: number;
  readonly code: string;
  readonly details: unknown[];

  constructor(status: number, message: string, code = "UNKNOWN_ERROR", details: unknown[] = []) {
    super(message);
    this.name = "ApiError";
    this.status = status;
    this.code = code;
    this.details = details;
  }
}

let refreshPromise: Promise<boolean> | null = null;

/** Call POST /auth/refresh once at a time; cookies carry the refresh token. */
function tryRefresh(): Promise<boolean> {
  refreshPromise ??= fetch(`${API_BASE_URL}/auth/refresh`, {
    method: "POST",
    credentials: "include",
  })
    .then((res) => res.ok)
    .catch(() => false)
    .finally(() => {
      refreshPromise = null;
    });
  return refreshPromise;
}

async function request<T>(
  path: string,
  init: RequestInit = {},
  retryOn401 = true,
): Promise<T> {
  const response = await fetch(`${API_BASE_URL}${path}`, {
    ...init,
    credentials: "include",
    headers: {
      "Content-Type": "application/json",
      ...init.headers,
    },
  });

  if (response.status === 401 && retryOn401 && !path.startsWith("/auth/")) {
    if (await tryRefresh()) {
      return request<T>(path, init, false);
    }
  }

  const body = (await response.json().catch(() => null)) as
    | ApiSuccess<T>
    | ApiErrorBody
    | null;

  if (!response.ok || !body || body.success !== true) {
    const errBody = body && body.success === false ? body : null;
    throw new ApiError(
      response.status,
      errBody?.message ?? `Request failed with status ${response.status}`,
      errBody?.error.code,
      errBody?.error.details,
    );
  }

  return body.data;
}

export const apiClient = {
  get: <T>(path: string) => request<T>(path),
  post: <T>(path: string, data?: unknown) =>
    request<T>(path, {
      method: "POST",
      body: data === undefined ? undefined : JSON.stringify(data),
    }),
  postWithHeaders: <T>(
    path: string,
    data: unknown,
    headers: Record<string, string>,
  ) =>
    request<T>(path, {
      method: "POST",
      body: JSON.stringify(data),
      headers,
    }),
  patch: <T>(path: string, data?: unknown) =>
    request<T>(path, {
      method: "PATCH",
      body: data === undefined ? undefined : JSON.stringify(data),
    }),
  delete: <T>(path: string) => request<T>(path, { method: "DELETE" }),
};
