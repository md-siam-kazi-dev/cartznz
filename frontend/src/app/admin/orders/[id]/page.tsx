"use client";

import { Suspense, use, useState } from "react";
import Link from "next/link";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { EmptyState } from "@/components/shared/empty-state";
import { AdminDetailSkeleton } from "@/components/skeletons/admin-skeletons";
import { Button } from "@/components/ui/button";
import {
  OrderStatusBadge,
  PaymentStatusBadge,
} from "@/components/admin/status-badge";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { CjFulfillmentPanel } from "@/features/admin/components/cj-fulfillment-panel";
import { formatUsd } from "@/lib/utils";
import { adminService } from "@/services/admin.service";
import type { AdminOrderDetail } from "@/types/admin";

const inputClass =
  "h-10 w-full rounded-md border border-input bg-background px-3 text-sm";
const labelClass = "text-xs font-medium uppercase tracking-wide text-muted-foreground";

function Section({
  title,
  children,
}: {
  title: string;
  children: React.ReactNode;
}) {
  return (
    <section className="rounded-xl border border-border bg-card">
      <h2 className="border-b border-border px-5 py-3.5 text-base font-semibold">
        {title}
      </h2>
      <div className="px-5 py-4">{children}</div>
    </section>
  );
}

function RefundDialog({
  order,
  onClose,
}: {
  order: AdminOrderDetail;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const payment = [...order.payments]
    .reverse()
    .find(
      (p) =>
        (p.status === "paid" || p.status === "partially_refunded") &&
        p.provider_transaction_id,
    );
  const remaining = payment ? payment.amount - payment.refunded_amount : 0;
  const [amount, setAmount] = useState("");
  const [restock, setRestock] = useState(false);
  const [reason, setReason] = useState("");
  const [submitting, setSubmitting] = useState(false);

  async function onSubmit(event: React.FormEvent) {
    event.preventDefault();
    const cents = amount.trim() === "" ? undefined : Math.round(Number(amount) * 100);
    if (cents !== undefined && (!Number.isFinite(cents) || cents <= 0)) {
      toast.error("Enter a refund amount greater than zero, or leave it blank for a full refund.");
      return;
    }
    setSubmitting(true);
    try {
      const result = await adminService.refundOrder(order.id, {
        amount_cents: cents,
        restock,
        reason: reason.trim() || undefined,
      });
      toast.success(
        `Refunded ${formatUsd(result.refunded_cents)} via Stripe (${result.refund_id})`,
      );
      queryClient.invalidateQueries({ queryKey: ["admin", "order", order.id] });
      queryClient.invalidateQueries({ queryKey: ["admin", "orders"] });
      onClose();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setSubmitting(false);
    }
  }

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
      <div className="absolute inset-0 bg-black/40" onClick={onClose} aria-hidden="true" />
      <form
        onSubmit={onSubmit}
        className="relative w-full max-w-md rounded-xl border border-border bg-card p-6"
        aria-label={`Refund order ${order.order_number}`}
      >
        <h2 className="text-lg font-semibold">Refund order {order.order_number}</h2>
        <p className="mt-1 text-sm text-muted-foreground">
          The refund is issued by Stripe to the customer&apos;s original
          payment method.{" "}
          {payment
            ? `${formatUsd(remaining)} of ${formatUsd(payment.amount)} is still refundable.`
            : "No paid Stripe payment was found for this order."}
        </p>
        <div className="mt-4 flex flex-col gap-4">
          <div>
            <label htmlFor="refund-amount" className={labelClass}>
              Amount (USD, blank = full remaining)
            </label>
            <input
              id="refund-amount"
              type="number"
              min="0.01"
              step="0.01"
              value={amount}
              onChange={(e) => setAmount(e.target.value)}
              placeholder={payment ? (remaining / 100).toFixed(2) : ""}
              className={inputClass}
            />
          </div>
          <label className="flex items-start gap-2 text-sm">
            <input
              type="checkbox"
              checked={restock}
              onChange={(e) => setRestock(e.target.checked)}
              className="mt-0.5"
            />
            <span>
              Restock the items
              <span className="block text-xs text-muted-foreground">
                Only available on a full refund of the remaining amount;
                returned items go back into stock.
              </span>
            </span>
          </label>
          <div>
            <label htmlFor="refund-reason" className={labelClass}>
              Reason (optional, stored in the order timeline)
            </label>
            <input
              id="refund-reason"
              value={reason}
              onChange={(e) => setReason(e.target.value)}
              className={inputClass}
            />
          </div>
        </div>
        <div className="mt-6 flex justify-end gap-2">
          <Button type="button" variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" variant="destructive" disabled={submitting || !payment}>
            {submitting ? "Refunding…" : "Issue refund"}
          </Button>
        </div>
      </form>
    </div>
  );
}

export default function AdminOrderDetailPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  return (
    <Suspense
      fallback={<AdminDetailSkeleton />}
    >
      <OrderDetail params={params} />
    </Suspense>
  );
}

function OrderDetail({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);
  const queryClient = useQueryClient();
  const orderQuery = useQuery({
    queryKey: ["admin", "order", id],
    queryFn: () => adminService.getOrder(id),
  });
  const order = orderQuery.data;

  const [targetStatus, setTargetStatus] = useState("");
  const [statusNote, setStatusNote] = useState("");
  const [trackingProvider, setTrackingProvider] = useState("");
  const [trackingNumber, setTrackingNumber] = useState("");
  const [trackingUrl, setTrackingUrl] = useState("");
  const [statusSubmitting, setStatusSubmitting] = useState(false);
  // Null = untouched; the editor then shows the saved note.
  const [noteDraft, setNoteDraft] = useState<string | null>(null);
  const [refundOpen, setRefundOpen] = useState(false);

  async function onStatusSubmit(event: React.FormEvent) {
    event.preventDefault();
    if (!order || !targetStatus) return;
    if (
      targetStatus === "cancelled" &&
      !window.confirm(
        "Cancel this order? Reserved stock is released and any coupon use is restored. This cannot be undone.",
      )
    ) {
      return;
    }
    setStatusSubmitting(true);
    try {
      await adminService.updateOrderStatus(order.id, {
        status: targetStatus,
        note: statusNote.trim() || undefined,
        tracking:
          targetStatus === "shipped"
            ? {
                provider: trackingProvider.trim() || undefined,
                tracking_number: trackingNumber.trim() || undefined,
                tracking_url: trackingUrl.trim() || undefined,
              }
            : undefined,
      });
      toast.success(`Order moved to ${targetStatus}`);
      setTargetStatus("");
      setStatusNote("");
      queryClient.invalidateQueries({ queryKey: ["admin", "order", order.id] });
      queryClient.invalidateQueries({ queryKey: ["admin", "orders"] });
    } catch (error) {
      // Includes the honest 409 for cancelling a paid order.
      toast.error(adminErrorMessage(error));
    } finally {
      setStatusSubmitting(false);
    }
  }

  async function onSaveNote() {
    if (!order) return;
    const value = (noteDraft ?? order.admin_note ?? "").trim();
    try {
      await adminService.updateOrderNotes(order.id, value || null);
      toast.success("Internal note saved");
      setNoteDraft(null);
      queryClient.invalidateQueries({ queryKey: ["admin", "order", order.id] });
    } catch (error) {
      toast.error(adminErrorMessage(error));
    }
  }

  if (orderQuery.isPending) {
    return <AdminDetailSkeleton />;
  }
  if (orderQuery.isError || !order) {
    return (
      <EmptyState
        title="Could not load this order"
        description={adminErrorMessage(orderQuery.error)}
      />
    );
  }

  const refundable = order.payments.some(
    (p) =>
      (p.status === "paid" || p.status === "partially_refunded") &&
      p.provider_transaction_id,
  );
  const address = order.shipping_address;

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center gap-3">
        <Link
          href="/admin/orders"
          className="text-sm text-muted-foreground hover:text-foreground"
        >
          ← Orders
        </Link>
        <h1 className="text-2xl font-semibold tracking-tight tabular-nums">
          {order.order_number}
        </h1>
        <OrderStatusBadge status={order.order_status} />
        <PaymentStatusBadge status={order.payment_status} />
        <span className="text-sm text-muted-foreground">
          Placed {new Date(order.created_at).toLocaleString()}
        </span>
      </div>

      <div className="grid grid-cols-1 gap-4 xl:grid-cols-3">
        <div className="flex flex-col gap-4 xl:col-span-2">
          <Section title="Items">
            <ul className="divide-y divide-border">
              {order.items.map((item, index) => (
                <li
                  key={`${item.product_id}-${item.variant_id ?? "base"}-${index}`}
                  className="flex items-center gap-3 py-3 first:pt-0 last:pb-0"
                >
                  <div className="min-w-0 flex-1">
                    <p className="text-sm font-medium">
                      {item.name}
                      {item.variant_name ? (
                        <span className="text-muted-foreground">
                          {" "}
                          — {item.variant_name}
                        </span>
                      ) : null}
                    </p>
                    <p className="text-xs text-muted-foreground tabular-nums">
                      SKU {item.sku} · {formatUsd(item.unit_price)} ×{" "}
                      {item.quantity}
                    </p>
                  </div>
                  <span className="text-sm font-medium tabular-nums">
                    {formatUsd(item.line_total)}
                  </span>
                </li>
              ))}
            </ul>
            <dl className="mt-4 flex flex-col gap-1.5 border-t border-border pt-4 text-sm">
              <div className="flex justify-between">
                <dt className="text-muted-foreground">Subtotal</dt>
                <dd className="tabular-nums">{formatUsd(order.pricing.subtotal)}</dd>
              </div>
              {order.pricing.discount > 0 && (
                <div className="flex justify-between">
                  <dt className="text-muted-foreground">
                    Discount{order.coupon ? ` (${order.coupon.code})` : ""}
                  </dt>
                  <dd className="tabular-nums">
                    −{formatUsd(order.pricing.discount)}
                  </dd>
                </div>
              )}
              <div className="flex justify-between">
                <dt className="text-muted-foreground">Shipping</dt>
                <dd className="tabular-nums">
                  {formatUsd(order.pricing.shippingCost)}
                </dd>
              </div>
              <div className="flex justify-between">
                <dt className="text-muted-foreground">Tax</dt>
                <dd className="tabular-nums">{formatUsd(order.pricing.tax)}</dd>
              </div>
              <div className="flex justify-between border-t border-border pt-2 text-base font-semibold">
                <dt>Total</dt>
                <dd className="tabular-nums">{formatUsd(order.pricing.total)}</dd>
              </div>
            </dl>
          </Section>

          <Section title="Payment">
            {order.payments.length === 0 ? (
              <p className="text-sm text-muted-foreground">
                No payment record for this order.
              </p>
            ) : (
              <ul className="flex flex-col gap-4">
                {order.payments.map((payment) => (
                  <li key={payment.id} className="text-sm">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="font-medium capitalize">
                        {payment.provider}
                      </span>
                      <PaymentStatusBadge status={payment.status} />
                      <span className="tabular-nums">
                        {formatUsd(payment.amount)}
                      </span>
                      {payment.refunded_amount > 0 && (
                        <span className="text-muted-foreground tabular-nums">
                          ({formatUsd(payment.refunded_amount)} refunded)
                        </span>
                      )}
                    </div>
                    <dl className="mt-2 grid grid-cols-1 gap-1 text-muted-foreground sm:grid-cols-2">
                      <div>
                        <dt className="inline font-medium">PaymentIntent: </dt>
                        <dd className="inline break-all font-mono text-xs">
                          {payment.provider_transaction_id ?? "—"}
                        </dd>
                      </div>
                      <div>
                        <dt className="inline font-medium">Paid at: </dt>
                        <dd className="inline">
                          {payment.paid_at
                            ? new Date(payment.paid_at).toLocaleString()
                            : "—"}
                        </dd>
                      </div>
                      {payment.refund_ids.length > 0 && (
                        <div className="sm:col-span-2">
                          <dt className="inline font-medium">Refund ids: </dt>
                          <dd className="inline break-all font-mono text-xs">
                            {payment.refund_ids.join(", ")}
                          </dd>
                        </div>
                      )}
                    </dl>
                  </li>
                ))}
              </ul>
            )}
            {refundable && (
              <div className="mt-4 border-t border-border pt-4">
                <Button variant="destructive" onClick={() => setRefundOpen(true)}>
                  Issue refund
                </Button>
                <p className="mt-2 text-xs text-muted-foreground">
                  Paid orders are cancelled through a refund, never directly —
                  the customer gets their money back first.
                </p>
              </div>
            )}
          </Section>

          {/* Renders only when the order contains CJ-linked items. */}
          <CjFulfillmentPanel orderId={order.id} />

          <Section title="Timeline">
            {order.status_history.length === 0 ? (
              <p className="text-sm text-muted-foreground">No status changes recorded.</p>
            ) : (
              <ol className="flex flex-col gap-3">
                {order.status_history.map((entry, index) => (
                  <li key={index} className="flex gap-3 text-sm">
                    <span className="mt-1.5 size-2 shrink-0 rounded-full bg-primary" aria-hidden="true" />
                    <div>
                      <p>
                        <span className="font-medium capitalize">
                          {entry.status.replace(/_/g, " ")}
                        </span>{" "}
                        <span className="text-muted-foreground tabular-nums">
                          {new Date(entry.created_at).toLocaleString()}
                        </span>
                      </p>
                      {entry.note && (
                        <p className="text-muted-foreground">{entry.note}</p>
                      )}
                    </div>
                  </li>
                ))}
              </ol>
            )}
          </Section>
        </div>

        <div className="flex flex-col gap-4">
          <Section title="Order actions">
            {order.allowed_transitions.length === 0 ? (
              <p className="text-sm text-muted-foreground">
                This order is in a terminal state — no further status changes
                are possible.
                {order.order_status === "returned" &&
                  " A refund can still be issued from the Payment section."}
              </p>
            ) : (
              <form onSubmit={onStatusSubmit} className="flex flex-col gap-3">
                <div>
                  <label htmlFor="next-status" className={labelClass}>
                    Move to
                  </label>
                  <select
                    id="next-status"
                    value={targetStatus}
                    onChange={(e) => setTargetStatus(e.target.value)}
                    className={inputClass}
                    required
                  >
                    <option value="">Select next status…</option>
                    {order.allowed_transitions.map((status) => (
                      <option key={status} value={status}>
                        {status.replace(/_/g, " ")}
                      </option>
                    ))}
                  </select>
                </div>
                {targetStatus === "shipped" && (
                  <>
                    <div>
                      <label htmlFor="tracking-provider" className={labelClass}>
                        Carrier (optional)
                      </label>
                      <input
                        id="tracking-provider"
                        value={trackingProvider}
                        onChange={(e) => setTrackingProvider(e.target.value)}
                        className={inputClass}
                      />
                    </div>
                    <div>
                      <label htmlFor="tracking-number" className={labelClass}>
                        Tracking number (optional)
                      </label>
                      <input
                        id="tracking-number"
                        value={trackingNumber}
                        onChange={(e) => setTrackingNumber(e.target.value)}
                        className={inputClass}
                      />
                    </div>
                    <div>
                      <label htmlFor="tracking-url" className={labelClass}>
                        Tracking URL (optional)
                      </label>
                      <input
                        id="tracking-url"
                        value={trackingUrl}
                        onChange={(e) => setTrackingUrl(e.target.value)}
                        className={inputClass}
                      />
                    </div>
                  </>
                )}
                <div>
                  <label htmlFor="status-note" className={labelClass}>
                    Note (optional, shown in timeline)
                  </label>
                  <input
                    id="status-note"
                    value={statusNote}
                    onChange={(e) => setStatusNote(e.target.value)}
                    className={inputClass}
                  />
                </div>
                <Button type="submit" disabled={statusSubmitting || !targetStatus}>
                  {statusSubmitting ? "Updating…" : "Update status"}
                </Button>
                {order.allowed_transitions.includes("cancelled") &&
                  (order.payment_status === "paid" ||
                    order.payment_status === "partially_refunded") && (
                    <p className="text-xs text-muted-foreground">
                      Note: cancelling a paid order is rejected — use the
                      refund action in the Payment section instead.
                    </p>
                  )}
              </form>
            )}
            {(order.shipping.tracking_number || order.shipping.provider) && (
              <dl className="mt-4 border-t border-border pt-3 text-sm">
                <div className="flex justify-between gap-3">
                  <dt className="text-muted-foreground">Carrier</dt>
                  <dd>{order.shipping.provider ?? "—"}</dd>
                </div>
                <div className="flex justify-between gap-3">
                  <dt className="text-muted-foreground">Tracking</dt>
                  <dd className="tabular-nums">
                    {order.shipping.tracking_url ? (
                      <a
                        href={order.shipping.tracking_url}
                        target="_blank"
                        rel="noreferrer"
                        className="hover:underline"
                      >
                        {order.shipping.tracking_number ?? "Track parcel"}
                      </a>
                    ) : (
                      (order.shipping.tracking_number ?? "—")
                    )}
                  </dd>
                </div>
              </dl>
            )}
          </Section>

          <Section title="Customer">
            <p className="text-sm font-medium">{order.customer.name}</p>
            <p className="text-sm text-muted-foreground">{order.customer.email}</p>
            {order.customer.phone && (
              <p className="text-sm text-muted-foreground tabular-nums">
                {order.customer.phone}
              </p>
            )}
            <Link
              href={`/admin/customers/${order.customer.id}`}
              className="mt-2 inline-block text-sm font-medium hover:underline"
            >
              View customer
            </Link>
          </Section>

          <Section title="Shipping address">
            <address className="text-sm not-italic leading-relaxed">
              {address.fullName}
              <br />
              {address.addressLine1}
              {address.addressLine2 ? (
                <>
                  <br />
                  {address.addressLine2}
                </>
              ) : null}
              <br />
              {address.city}, {address.state} {address.postalCode}
              <br />
              {address.country}
              <br />
              <span className="text-muted-foreground tabular-nums">
                {address.phone}
              </span>
            </address>
            {order.customer_note && (
              <p className="mt-3 border-t border-border pt-3 text-sm text-muted-foreground">
                Customer note: {order.customer_note}
              </p>
            )}
          </Section>

          <Section title="Internal notes">
            <label htmlFor="admin-note" className="sr-only">
              Internal admin note
            </label>
            <textarea
              id="admin-note"
              value={noteDraft ?? order.admin_note ?? ""}
              onChange={(e) => setNoteDraft(e.target.value)}
              rows={4}
              placeholder="Only visible to admins…"
              className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm"
            />
            <Button
              className="mt-3"
              variant="outline"
              onClick={onSaveNote}
              disabled={
                noteDraft === null ||
                noteDraft === (order.admin_note ?? "")
              }
            >
              Save note
            </Button>
          </Section>
        </div>
      </div>

      {refundOpen && (
        <RefundDialog order={order} onClose={() => setRefundOpen(false)} />
      )}
    </div>
  );
}
