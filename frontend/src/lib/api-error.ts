/**
 * Client-safe API error + Server Action result types.
 *
 * BFF pattern: the browser never calls the Rust backend directly. Client
 * components call Server Actions (src/actions/*), which talk to the
 * backend server-side and return a serializable ActionResult. The service
 * layer (src/services/*) unwraps results back into the throw-on-error
 * shape the UI has always handled, reconstructing this ApiError on the
 * client so `instanceof ApiError` checks and .status/.code/.message
 * behave exactly as they did with the old browser api-client.
 */
export class ApiError extends Error {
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
    this.name = "ApiError";
    this.status = status;
    this.code = code;
    this.details = details;
  }
}

/** Serializable result returned by every Server Action. */
export type ActionResult<T> =
  | { ok: true; data: T }
  | {
      ok: false;
      error: {
        status: number;
        code: string;
        message: string;
        details: unknown[];
      };
    };

/** Unwrap an ActionResult, throwing ApiError on failure. */
export function unwrap<T>(result: ActionResult<T>): T {
  if (result.ok) return result.data;
  throw new ApiError(
    result.error.status,
    result.error.message,
    result.error.code,
    result.error.details,
  );
}
