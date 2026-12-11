import "server-only";

import { cookies } from "next/headers";

import type { ActionResult } from "@/lib/api-error";
import type { ApiErrorBody, ApiSuccess } from "@/types/api";

/**
 * Server-only Rust backend client (BFF pattern).
 *
 * The backend base URL lives in the NON-public env var BACKEND_API_URL,
 * which Next.js never inlines into the browser bundle — the browser only
 * ever talks to this Next.js server (via Server Actions and the export
 * Route Handler), and this module is the single place that knows where
 * the backend is. The `server-only` import above makes any accidental
 * import from a client component a build error.
 *
 * Auth is the backend's HttpOnly cookies (access_token / refresh_token).
 * This client reads the incoming request cookies via next/headers,
 * forwards them to the backend, and propagates backend Set-Cookie
 * headers (login, refresh rotation, logout) back to the browser through
 * the Next cookie store — faithfully preserving the attributes the
 * backend sent (HttpOnly, SameSite, Secure, Path, Max-Age).
 */

const BACKEND_API_URL =
  process.env.BACKEND_API_URL ?? "http://localhost:8080/api/v1";

/** Server-side counterpart of the client's ApiError. Never crosses the
 *  wire — Server Actions convert it into a serializable ActionResult. */
export class BackendError extends Error {
  readonly status: number;
  readonly code: string;
  readonly details: unknown[];

  constructor(
    status: number,
    message: string,
    code = "UNKNOWN_ERROR",
    details: unknown[] = [],
  ) {
    super(message);
    this.name = "BackendError";
    this.status = status;
    this.code = code;
    this.details = details;
  }
}

/** Run a backend call and convert the outcome into an ActionResult. */
export async function runAction<T>(
  fn: () => Promise<T>,
): Promise<ActionResult<T>> {
  try {
    return { ok: true, data: await fn() };
  } catch (err) {
    if (err instanceof BackendError) {
      return {
        ok: false,
        error: {
          status: err.status,
          code: err.code,
          message: err.message,
          details: err.details,
        },
      };
    }
    throw err;
  }
}

// --- Cookie plumbing ----------------------------------------------------

/** Serialize the incoming request cookies into a Cookie header. Outside
 *  a request scope (e.g. build-time prerendering) there are no cookies —
 *  public endpoints are then called anonymously, as before. */
async function readCookieHeader(): Promise<string> {
  try {
    const store = await cookies();
    return store
      .getAll()
      .map((c) => `${c.name}=${c.value}`)
      .join("; ");
  } catch {
    return "";
  }
}

interface ParsedSetCookie {
  name: string;
  value: string;
  options: {
    httpOnly?: boolean;
    secure?: boolean;
    sameSite?: "lax" | "strict" | "none";
    path?: string;
    maxAge?: number;
    expires?: Date;
  };
}

function parseSetCookie(raw: string): ParsedSetCookie | null {
  const parts = raw.split(";");
  const first = parts[0]?.trim();
  if (!first) return null;
  const eq = first.indexOf("=");
  if (eq <= 0) return null;
  const parsed: ParsedSetCookie = {
    name: first.slice(0, eq).trim(),
    value: first.slice(eq + 1).trim(),
    options: {},
  };
  for (const attr of parts.slice(1)) {
    const [rawKey, ...rest] = attr.split("=");
    const key = rawKey.trim().toLowerCase();
    const value = rest.join("=").trim();
    switch (key) {
      case "httponly":
        parsed.options.httpOnly = true;
        break;
      case "secure":
        parsed.options.secure = true;
        break;
      case "samesite": {
        const v = value.toLowerCase();
        if (v === "lax" || v === "strict" || v === "none") {
          parsed.options.sameSite = v;
        }
        break;
      }
      case "path":
        parsed.options.path = value;
        break;
      case "max-age": {
        const n = Number.parseInt(value, 10);
        if (Number.isFinite(n)) parsed.options.maxAge = n;
        break;
      }
      case "expires": {
        const d = new Date(value);
        if (!Number.isNaN(d.getTime())) parsed.options.expires = d;
        break;
      }
    }
  }
  return parsed;
}

function getSetCookies(response: Response): string[] {
  const headers = response.headers as Headers & {
    getSetCookie?: () => string[];
  };
  if (typeof headers.getSetCookie === "function") {
    return headers.getSetCookie();
  }
  const combined = response.headers.get("set-cookie");
  return combined ? [combined] : [];
}

/**
 * Write backend Set-Cookie values into the Next cookie store so they are
 * sent to the browser. This only works in a mutable context (Server
 * Action or Route Handler); during Server Component rendering Next
 * forbids cookie writes, so failures are swallowed — the refresh retry
 * below still uses the fresh values for the current request.
 */
async function applySetCookies(rawCookies: string[]): Promise<void> {
  if (rawCookies.length === 0) return;
  try {
    const store = await cookies();
    for (const raw of rawCookies) {
      const parsed = parseSetCookie(raw);
      if (parsed) store.set(parsed.name, parsed.value, parsed.options);
    }
  } catch {
    // Read-only cookie store (RSC render): nothing to propagate.
  }
}

/** Merge Set-Cookie name/value pairs into an existing Cookie header. */
function mergeCookieHeader(header: string, rawCookies: string[]): string {
  const jar = new Map<string, string>();
  for (const part of header.split(";")) {
    const trimmed = part.trim();
    if (!trimmed) continue;
    const eq = trimmed.indexOf("=");
    if (eq > 0) jar.set(trimmed.slice(0, eq).trim(), trimmed.slice(eq + 1).trim());
  }
  for (const raw of rawCookies) {
    const parsed = parseSetCookie(raw);
    if (parsed) jar.set(parsed.name, parsed.value);
  }
  return [...jar.entries()].map(([k, v]) => `${k}=${v}`).join("; ");
}

// --- Requests -----------------------------------------------------------

interface BackendInit {
  method?: string;
  body?: unknown;
  headers?: Record<string, string>;
}

async function rawFetch(
  path: string,
  init: BackendInit,
  cookieHeader: string,
): Promise<Response> {
  return fetch(`${BACKEND_API_URL}${path}`, {
    method: init.method ?? "GET",
    headers: {
      ...(init.body !== undefined
        ? { "Content-Type": "application/json" }
        : {}),
      ...(cookieHeader ? { Cookie: cookieHeader } : {}),
      ...init.headers,
    },
    body: init.body === undefined ? undefined : JSON.stringify(init.body),
    cache: "no-store",
  });
}

/**
 * Fetch with cookie forwarding and a single server-side refresh-on-401:
 * on 401 (outside /auth/*), POST /auth/refresh with the current cookies;
 * if it succeeds, propagate the rotated cookies and retry once with the
 * fresh cookie values. Returns the final response plus every Set-Cookie
 * value seen (already applied to the cookie store when possible).
 */
async function fetchWithRefresh(
  path: string,
  init: BackendInit,
): Promise<{ response: Response; setCookies: string[] }> {
  const cookieHeader = await readCookieHeader();
  const setCookies: string[] = [];

  let response = await rawFetch(path, init, cookieHeader);
  setCookies.push(...getSetCookies(response));

  if (response.status === 401 && !path.startsWith("/auth/")) {
    const refresh = await rawFetch(
      "/auth/refresh",
      { method: "POST" },
      cookieHeader,
    ).catch(() => null);
    if (refresh?.ok) {
      const refreshCookies = getSetCookies(refresh);
      setCookies.push(...refreshCookies);
      response = await rawFetch(
        path,
        init,
        mergeCookieHeader(cookieHeader, refreshCookies),
      );
      setCookies.push(...getSetCookies(response));
    }
  }

  await applySetCookies(setCookies);
  return { response, setCookies };
}

/** JSON request against the backend; unwraps the standard envelope and
 *  throws BackendError on failure. */
export async function backendRequest<T>(
  path: string,
  init: BackendInit = {},
): Promise<T> {
  const { response } = await fetchWithRefresh(path, init);

  const body = (await response.json().catch(() => null)) as
    | ApiSuccess<T>
    | ApiErrorBody
    | null;

  if (!response.ok || !body || body.success !== true) {
    const errBody = body && body.success === false ? body : null;
    throw new BackendError(
      response.status,
      errBody?.message ?? `Request failed with status ${response.status}`,
      errBody?.error.code,
      errBody?.error.details,
    );
  }

  return body.data;
}

/**
 * Raw (non-JSON) request for the CSV export Route Handler: returns the
 * backend response untouched so it can be streamed to the browser, plus
 * any Set-Cookie values (e.g. from a refresh) for the handler to forward.
 */
export async function backendRawRequest(
  path: string,
): Promise<{ response: Response; setCookies: string[] }> {
  return fetchWithRefresh(path, {});
}

/**
 * Anonymous GET for public data (catalog, blog): no cookie read, so
 * it is safe inside "use cache" functions and build-time prerender.
 * Public endpoints return the same payload signed in or out.
 */
export async function backendPublicGet<T>(path: string): Promise<T> {
  const response = await rawFetch(path, {}, "");
  const body = (await response.json().catch(() => null)) as
    | ApiSuccess<T>
    | ApiErrorBody
    | null;
  if (!response.ok || !body || body.success !== true) {
    const errBody = body && body.success === false ? body : null;
    throw new BackendError(
      response.status,
      errBody?.message ?? `Request failed with status ${response.status}`,
      errBody?.error.code,
      errBody?.error.details,
    );
  }
  return body.data;
}

export const backend = {
  get: <T>(path: string) => backendRequest<T>(path),
  post: <T>(path: string, body?: unknown, headers?: Record<string, string>) =>
    backendRequest<T>(path, { method: "POST", body, headers }),
  patch: <T>(path: string, body?: unknown) =>
    backendRequest<T>(path, { method: "PATCH", body }),
  put: <T>(path: string, body?: unknown) =>
    backendRequest<T>(path, { method: "PUT", body }),
  delete: <T>(path: string) => backendRequest<T>(path, { method: "DELETE" }),
};
