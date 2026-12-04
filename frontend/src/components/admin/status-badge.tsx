import { cn } from "@/lib/utils";

/**
 * Status badges for the admin area. Every status pairs a subtle tint
 * with a readable text label — status is never carried by color
 * alone (DESIGN.md sections 17–19).
 */

const ORDER_STYLES: Record<string, string> = {
  pending: "border-amber-200 bg-amber-50 text-amber-900",
  confirmed: "border-sky-200 bg-sky-50 text-sky-900",
  processing: "border-cyan-200 bg-cyan-50 text-cyan-900",
  shipped: "border-teal-200 bg-teal-50 text-teal-900",
  delivered: "border-green-200 bg-green-50 text-green-900",
  cancelled: "border-red-200 bg-red-50 text-red-900",
  returned: "border-orange-200 bg-orange-50 text-orange-900",
  refunded: "border-stone-300 bg-stone-100 text-stone-800",
};

const PAYMENT_STYLES: Record<string, string> = {
  paid: "border-green-200 bg-green-50 text-green-900",
  pending: "border-amber-200 bg-amber-50 text-amber-900",
  failed: "border-red-200 bg-red-50 text-red-900",
  refunded: "border-stone-300 bg-stone-100 text-stone-800",
  partially_refunded: "border-orange-200 bg-orange-50 text-orange-900",
};

const REVIEW_STYLES: Record<string, string> = {
  pending: "border-amber-200 bg-amber-50 text-amber-900",
  approved: "border-green-200 bg-green-50 text-green-900",
  rejected: "border-red-200 bg-red-50 text-red-900",
  hidden: "border-stone-300 bg-stone-100 text-stone-800",
};

function label(status: string): string {
  const text = status.replace(/_/g, " ");
  return text.charAt(0).toUpperCase() + text.slice(1);
}

function Badge({
  status,
  styles,
}: {
  status: string;
  styles: Record<string, string>;
}) {
  return (
    <span
      className={cn(
        "inline-flex items-center whitespace-nowrap rounded-full border px-2 py-0.5 text-xs font-medium",
        styles[status] ?? "border-border bg-muted text-muted-foreground",
      )}
    >
      {label(status)}
    </span>
  );
}

export function OrderStatusBadge({ status }: { status: string }) {
  return <Badge status={status} styles={ORDER_STYLES} />;
}

export function PaymentStatusBadge({ status }: { status: string }) {
  return <Badge status={status} styles={PAYMENT_STYLES} />;
}

export function ReviewStatusBadge({ status }: { status: string }) {
  return <Badge status={status} styles={REVIEW_STYLES} />;
}

export function StockStatusBadge({
  available,
  threshold,
}: {
  available: number;
  threshold: number;
}) {
  if (available <= 0) {
    return (
      <span className="inline-flex items-center whitespace-nowrap rounded-full border border-red-200 bg-red-50 px-2 py-0.5 text-xs font-medium text-red-900">
        Out of stock
      </span>
    );
  }
  if (available <= threshold) {
    return (
      <span className="inline-flex items-center whitespace-nowrap rounded-full border border-amber-200 bg-amber-50 px-2 py-0.5 text-xs font-medium text-amber-900">
        Low stock
      </span>
    );
  }
  return (
    <span className="inline-flex items-center whitespace-nowrap rounded-full border border-green-200 bg-green-50 px-2 py-0.5 text-xs font-medium text-green-900">
      In stock
    </span>
  );
}
