"use client";

import { useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { formatUsd } from "@/lib/utils";
import { cjService } from "@/services/cj.service";
import type { CjFreightQuote } from "@/types/cj";

const STATUS_LABELS: Record<string, string> = {
  created: "Created at CJ — unpaid",
  confirmed: "Confirmed at CJ — unpaid",
  paid: "Paid",
  processing: "Processing at CJ",
  shipped: "Shipped",
  delivered: "Delivered",
  cancelled: "Cancelled at CJ",
  failed: "Creation failed",
};

const labelClass =
  "text-xs font-medium uppercase tracking-wide text-muted-foreground";

function StatusChip({ status }: { status: string }) {
  return (
    <span className="inline-flex items-center rounded-full border border-border px-2.5 py-0.5 text-xs font-medium">
      {STATUS_LABELS[status] ?? status}
    </span>
  );
}

function Row({ label, children }: { label: string; children: React.ReactNode }) {
  return (
    <div className="flex items-baseline justify-between gap-3">
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="text-right font-medium tabular-nums">{children}</dd>
    </div>
  );
}

/**
 * CJ fulfillment panel for the admin order detail page. Renders
 * only when the order contains CJ-linked items. Every CJ call is an
 * explicit admin click — freight quotes, order creation, and
 * payment (which spends the real CJ balance, behind a two-step
 * inline confirm) never happen automatically.
 */
export function CjFulfillmentPanel({ orderId }: { orderId: string }) {
  const queryClient = useQueryClient();
  const viewQuery = useQuery({
    queryKey: ["admin", "cj-fulfillment", orderId],
    queryFn: () => cjService.getFulfillment(orderId),
  });

  const [quotes, setQuotes] = useState<CjFreightQuote[] | null>(null);
  const [selectedLogistics, setSelectedLogistics] = useState("");
  const [sandbox, setSandbox] = useState(false);
  const [busy, setBusy] = useState<string | null>(null);
  const [payArmed, setPayArmed] = useState(false);

  const view = viewQuery.data;
  if (viewQuery.isPending || viewQuery.isError || !view || !view.has_cj_items) {
    return null;
  }

  const fulfillment = view.fulfillment;
  const status = fulfillment?.status;

  function refresh() {
    queryClient.invalidateQueries({
      queryKey: ["admin", "cj-fulfillment", orderId],
    });
    // Sync may have written CJ tracking onto the local order.
    queryClient.invalidateQueries({ queryKey: ["admin", "order", orderId] });
  }

  async function run(
    action: string,
    fn: () => Promise<unknown>,
    success: string,
    after?: () => void,
  ) {
    setBusy(action);
    try {
      await fn();
      toast.success(success);
      after?.();
      refresh();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setBusy(null);
    }
  }

  async function onGetQuotes() {
    setBusy("freight");
    try {
      const result = await cjService.freightQuotes(orderId);
      setQuotes(result);
      setSelectedLogistics(result[0]?.logistics_name ?? "");
      if (result.length === 0) {
        toast.error("CJ returned no shipping options for this order.");
      }
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setBusy(null);
    }
  }

  const selectedQuote = quotes?.find(
    (q) => q.logistics_name === selectedLogistics,
  );

  function onSendToCj() {
    if (!selectedQuote) return;
    void run(
      "create",
      () =>
        cjService.createOrder(orderId, {
          logistics_name: selectedQuote.logistics_name,
          sandbox,
          freight_cents: selectedQuote.total_postage_cents,
        }),
      sandbox ? "Sandbox CJ order created" : "Order sent to CJ",
      () => setQuotes(null),
    );
  }

  function onConfirmPay() {
    void run("pay", () => cjService.confirmPay(orderId), "CJ order paid", () =>
      setPayArmed(false),
    );
  }

  function onSync() {
    void run("sync", () => cjService.syncFulfillment(orderId), "CJ status synced");
  }

  function onCancel() {
    void run(
      "cancel",
      () => cjService.cancelFulfillment(orderId),
      "CJ order cancelled",
      () => setQuotes(null),
    );
  }

  const canQuote =
    !fulfillment || status === "cancelled" || status === "failed";
  const canPay = status === "created" || status === "confirmed";
  const canSync =
    fulfillment != null && status !== "cancelled" && status !== "failed";

  return (
    <section className="rounded-xl border border-border bg-card">
      <div className="flex flex-wrap items-center gap-3 border-b border-border px-5 py-3.5">
        <h2 className="text-base font-semibold">CJ fulfillment</h2>
        {fulfillment ? (
          <StatusChip status={fulfillment.status} />
        ) : (
          <span className="inline-flex items-center rounded-full border border-border px-2.5 py-0.5 text-xs font-medium">
            Not sent to CJ
          </span>
        )}
        {fulfillment?.sandbox && (
          <span className="inline-flex items-center rounded-full border border-border px-2.5 py-0.5 text-xs font-medium text-muted-foreground">
            Sandbox test order
          </span>
        )}
      </div>

      <div className="flex flex-col gap-4 px-5 py-4">
        {!view.configured && (
          <p className="rounded-md border border-border px-3 py-2 text-sm text-muted-foreground">
            CJ is not connected. Connect it on the CJ Import page before
            sending orders — the actions below will fail until then.
          </p>
        )}
        {view.balance && (
          <p className="text-sm text-muted-foreground">
            CJ balance:{" "}
            <span className="font-medium text-foreground tabular-nums">
              {formatUsd(view.balance.amount_cents)}
            </span>{" "}
            available
            {view.balance.freeze_cents > 0 && (
              <>
                {" "}
                · {formatUsd(view.balance.freeze_cents)} frozen
              </>
            )}
          </p>
        )}

        {fulfillment && (
          <dl className="flex flex-col gap-1.5 text-sm">
            <Row label="CJ order">
              <span className="break-all font-mono text-xs">
                {fulfillment.cj_order_code ?? fulfillment.cj_order_id ?? "—"}
              </span>
            </Row>
            {fulfillment.logistics_name && (
              <Row label="Logistics">{fulfillment.logistics_name}</Row>
            )}
            {fulfillment.freight_cents > 0 && (
              <Row label="Freight">{formatUsd(fulfillment.freight_cents)}</Row>
            )}
            {fulfillment.cj_total_cents != null && (
              <Row label="CJ total">{formatUsd(fulfillment.cj_total_cents)}</Row>
            )}
            {fulfillment.tracking_number && (
              <Row label="Tracking">{fulfillment.tracking_number}</Row>
            )}
            {fulfillment.last_synced_at && (
              <Row label="Last synced">
                {new Date(fulfillment.last_synced_at).toLocaleString()}
              </Row>
            )}
          </dl>
        )}
        {fulfillment?.last_error && (
          <p className="rounded-md border border-border px-3 py-2 text-sm text-destructive">
            Last CJ error: {fulfillment.last_error}
          </p>
        )}

        {canQuote && (
          <div className="flex flex-col gap-3">
            {quotes === null ? (
              <div>
                <Button
                  variant="outline"
                  onClick={onGetQuotes}
                  disabled={busy !== null}
                >
                  {busy === "freight" ? "Getting quotes…" : "Get freight quotes"}
                </Button>
                <p className="mt-2 text-xs text-muted-foreground">
                  Quotes come from CJ for this order&apos;s items and
                  destination. Sending the order to CJ is a separate step.
                </p>
              </div>
            ) : (
              <>
                <fieldset className="flex flex-col gap-2">
                  <legend className={labelClass}>Shipping option</legend>
                  {quotes.map((quote) => (
                    <label
                      key={quote.logistics_name}
                      className="flex cursor-pointer items-center gap-3 rounded-md border border-border px-3 py-2 text-sm"
                    >
                      <input
                        type="radio"
                        name="cj-logistics"
                        value={quote.logistics_name}
                        checked={selectedLogistics === quote.logistics_name}
                        onChange={() => setSelectedLogistics(quote.logistics_name)}
                      />
                      <span className="min-w-0 flex-1">
                        <span className="font-medium">{quote.logistics_name}</span>
                        {quote.aging && (
                          <span className="block text-xs text-muted-foreground">
                            {quote.aging}
                          </span>
                        )}
                      </span>
                      <span className="tabular-nums">
                        {formatUsd(quote.total_postage_cents)}
                        <span className="block text-right text-xs text-muted-foreground">
                          incl. taxes &amp; fees
                        </span>
                      </span>
                    </label>
                  ))}
                </fieldset>
                <label className="flex items-start gap-2 text-sm">
                  <input
                    type="checkbox"
                    checked={sandbox}
                    onChange={(e) => setSandbox(e.target.checked)}
                    className="mt-0.5"
                  />
                  <span>
                    Sandbox test order
                    <span className="block text-xs text-muted-foreground">
                      CJ simulates the order — no real stock is reserved and
                      no balance is charged.
                    </span>
                  </span>
                </label>
                <div className="flex flex-wrap gap-2">
                  <Button
                    onClick={onSendToCj}
                    disabled={busy !== null || !selectedQuote}
                  >
                    {busy === "create" ? "Sending…" : "Send order to CJ"}
                  </Button>
                  <Button
                    variant="outline"
                    onClick={onGetQuotes}
                    disabled={busy !== null}
                  >
                    Refresh quotes
                  </Button>
                </div>
              </>
            )}
          </div>
        )}

        {canPay && fulfillment && (
          <div className="flex flex-col gap-3 border-t border-border pt-4">
            {payArmed ? (
              <div className="rounded-md border border-border px-3 py-3">
                <p className="text-sm">
                  Pay{" "}
                  <span className="font-semibold tabular-nums">
                    {fulfillment.cj_total_cents != null
                      ? formatUsd(fulfillment.cj_total_cents)
                      : "the CJ total"}
                  </span>{" "}
                  from the CJ balance? This spends real CJ funds and cannot
                  be undone here.
                </p>
                <div className="mt-3 flex flex-wrap gap-2">
                  <Button
                    variant="destructive"
                    onClick={onConfirmPay}
                    disabled={busy !== null}
                  >
                    {busy === "pay" ? "Paying…" : "Confirm payment"}
                  </Button>
                  <Button
                    variant="outline"
                    onClick={() => setPayArmed(false)}
                    disabled={busy !== null}
                  >
                    Keep unpaid
                  </Button>
                </div>
              </div>
            ) : (
              <div>
                <Button onClick={() => setPayArmed(true)} disabled={busy !== null}>
                  {status === "confirmed"
                    ? "Pay from CJ balance"
                    : "Confirm & pay from CJ balance"}
                </Button>
                <p className="mt-2 text-xs text-muted-foreground">
                  {status === "created"
                    ? "Confirms the order at CJ, then pays it from the CJ balance."
                    : "Already confirmed at CJ — this only takes the payment."}{" "}
                  Nothing is charged until you confirm on the next step.
                </p>
              </div>
            )}
          </div>
        )}

        {(canSync || status === "created") && (
          <div className="flex flex-wrap gap-2 border-t border-border pt-4">
            {canSync && (
              <Button variant="outline" onClick={onSync} disabled={busy !== null}>
                {busy === "sync" ? "Syncing…" : "Sync status from CJ"}
              </Button>
            )}
            {status === "created" && (
              <Button
                variant="outline"
                onClick={onCancel}
                disabled={busy !== null}
                className="text-destructive"
              >
                {busy === "cancel" ? "Cancelling…" : "Cancel CJ order"}
              </Button>
            )}
          </div>
        )}
      </div>
    </section>
  );
}
