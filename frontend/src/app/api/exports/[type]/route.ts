import { backendRawRequest } from "@/server/backend";
import type { ExportType } from "@/types/analytics";

/**
 * CSV export proxy (Route Handler, NOT a Server Action).
 *
 * Server Actions return serialized values — they cannot stream a file
 * download. So analytics CSV exports go through this handler instead:
 * the browser requests /api/exports/<type> on THIS Next.js origin, and
 * the handler calls the Rust backend server-side (cookie forwarding and
 * refresh-on-401 handled by src/server/backend.ts) and streams the CSV
 * straight back. The backend URL never reaches the browser.
 */

const EXPORT_TYPES: ExportType[] = ["sales", "products", "customers", "orders"];

export async function GET(
  request: Request,
  { params }: { params: Promise<{ type: string }> },
) {
  const { type } = await params;
  if (!EXPORT_TYPES.includes(type as ExportType)) {
    return new Response("Unknown export type", { status: 404 });
  }

  const { searchParams } = new URL(request.url);
  const backendParams = new URLSearchParams({ type });
  for (const key of ["from", "to", "granularity"] as const) {
    const value = searchParams.get(key);
    if (value) backendParams.set(key, value);
  }

  const { response, setCookies } = await backendRawRequest(
    `/admin/analytics/export?${backendParams.toString()}`,
  );

  const headers = new Headers();
  const contentType = response.headers.get("content-type");
  if (contentType) headers.set("content-type", contentType);
  const disposition = response.headers.get("content-disposition");
  if (disposition) headers.set("content-disposition", disposition);
  // Forward any rotated auth cookies (e.g. from a refresh during export).
  for (const cookie of setCookies) headers.append("set-cookie", cookie);

  return new Response(response.body, {
    status: response.status,
    headers,
  });
}
