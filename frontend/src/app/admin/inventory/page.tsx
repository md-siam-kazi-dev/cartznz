"use client";

import { useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import {
  AdminCard,
  AdminCardActions,
  AdminCardHeader,
  AdminCardRow,
  MobileCardList,
} from "@/components/admin/responsive-cards";
import { EmptyState } from "@/components/shared/empty-state";
import { TableSkeleton } from "@/components/skeletons/admin-skeletons";
import { Button } from "@/components/ui/button";
import { Pagination } from "@/components/admin/pagination";
import { StockStatusBadge } from "@/components/admin/status-badge";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { adminService } from "@/services/admin.service";
import { productService } from "@/services/product.service";
import type { LowStockRow } from "@/types/admin";

const inputClass =
  "h-10 rounded-md border border-input bg-background px-3 text-sm";

function AdjustDialog({
  row,
  onClose,
}: {
  row: LowStockRow;
  onClose: () => void;
}) {
  const queryClient = useQueryClient();
  const [mode, setMode] = useState<"delta" | "set">("delta");
  const [value, setValue] = useState("");
  const [reason, setReason] = useState("");
  const [submitting, setSubmitting] = useState(false);

  async function onSubmit(event: React.FormEvent) {
    event.preventDefault();
    const parsed = Number(value);
    if (!Number.isFinite(parsed) || value.trim() === "") {
      toast.error("Enter a quantity.");
      return;
    }
    if (reason.trim() === "") {
      toast.error("A reason is required for every stock adjustment.");
      return;
    }
    setSubmitting(true);
    try {
      const result = await productService.adjustInventory(row.product_id, {
        variant_id: row.variant_id ?? undefined,
        delta: mode === "delta" ? parsed : undefined,
        new_quantity: mode === "set" ? parsed : undefined,
        reason: reason.trim(),
      });
      toast.success(
        `Stock updated: ${result.previous_quantity} → ${result.new_quantity}`,
      );
      queryClient.invalidateQueries({ queryKey: ["admin", "inventory"] });
      queryClient.invalidateQueries({ queryKey: ["admin", "movements"] });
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
        aria-label={`Adjust stock for ${row.product_name}`}
      >
        <h2 className="text-lg font-semibold">Adjust stock</h2>
        <p className="mt-1 text-sm text-muted-foreground">
          {row.product_name}
          {row.variant_name ? ` — ${row.variant_name}` : ""} · SKU {row.sku} ·
          currently <span className="tabular-nums">{row.quantity}</span> on hand,{" "}
          <span className="tabular-nums">{row.reserved}</span> reserved.
        </p>
        <div className="mt-4 flex flex-col gap-4">
          <div>
            <label htmlFor="adjust-mode" className="text-xs font-medium uppercase tracking-wide text-muted-foreground">
              Adjustment type
            </label>
            <select
              id="adjust-mode"
              value={mode}
              onChange={(e) => setMode(e.target.value as "delta" | "set")}
              className={`${inputClass} w-full`}
            >
              <option value="delta">Add / remove (delta)</option>
              <option value="set">Set exact quantity</option>
            </select>
          </div>
          <div>
            <label htmlFor="adjust-value" className="text-xs font-medium uppercase tracking-wide text-muted-foreground">
              {mode === "delta" ? "Delta (e.g. 10 or −3)" : "New quantity"}
            </label>
            <input
              id="adjust-value"
              type="number"
              value={value}
              onChange={(e) => setValue(e.target.value)}
              className={`${inputClass} w-full tabular-nums`}
              required
            />
          </div>
          <div>
            <label htmlFor="adjust-reason" className="text-xs font-medium uppercase tracking-wide text-muted-foreground">
              Reason (required, recorded in movement history)
            </label>
            <input
              id="adjust-reason"
              value={reason}
              onChange={(e) => setReason(e.target.value)}
              placeholder="e.g. Restocked from supplier delivery"
              className={`${inputClass} w-full`}
              required
            />
          </div>
        </div>
        <div className="mt-6 flex justify-end gap-2">
          <Button type="button" variant="outline" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" disabled={submitting}>
            {submitting ? "Saving…" : "Save adjustment"}
          </Button>
        </div>
      </form>
    </div>
  );
}

export default function AdminInventoryPage() {
  const [search, setSearch] = useState("");
  const [lowOnly, setLowOnly] = useState(false);
  const [adjustRow, setAdjustRow] = useState<LowStockRow | null>(null);
  const [historyProduct, setHistoryProduct] = useState<LowStockRow | null>(null);
  const [movementsPage, setMovementsPage] = useState(1);

  const inventory = useQuery({
    queryKey: ["admin", "inventory", { search, lowOnly }],
    queryFn: () =>
      adminService.listInventory({
        q: search || undefined,
        low_stock_only: lowOnly || undefined,
      }),
  });

  const movements = useQuery({
    queryKey: ["admin", "movements", historyProduct?.product_id, movementsPage],
    queryFn: () =>
      adminService.listMovements({
        product_id: historyProduct?.product_id,
        page: movementsPage,
        limit: 10,
      }),
    enabled: historyProduct !== null,
  });

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-2xl font-semibold tracking-tight">Inventory</h1>

      <div className="flex flex-wrap items-center gap-3">
        <input
          type="search"
          value={search}
          onChange={(e) => setSearch(e.target.value)}
          placeholder="Search product name or SKU…"
          aria-label="Search inventory"
          className={`${inputClass} w-72`}
        />
        <label className="flex items-center gap-2 text-sm">
          <input
            type="checkbox"
            checked={lowOnly}
            onChange={(e) => setLowOnly(e.target.checked)}
          />
          Low stock only
        </label>
      </div>

      {inventory.isPending ? (
        <TableSkeleton rows={8} cols={8} />
      ) : inventory.isError ? (
        <EmptyState
          title="Could not load inventory"
          description={adminErrorMessage(inventory.error)}
        />
      ) : inventory.data.length === 0 ? (
        <EmptyState
          title="No stock rows found"
          description={
            lowOnly
              ? "Nothing is at or below its low-stock threshold."
              : "No tracked inventory matches your search."
          }
        />
      ) : (
        <>
        <MobileCardList>
          {inventory.data.map((row) => (
            <AdminCard key={`${row.product_id}-${row.variant_id ?? "base"}`}>
              <AdminCardHeader
                title={
                  row.variant_name
                    ? `${row.product_name} — ${row.variant_name}`
                    : row.product_name
                }
                badge={
                  <StockStatusBadge
                    available={row.available}
                    threshold={row.low_stock_threshold}
                  />
                }
              />
              <AdminCardRow label="SKU">{row.sku}</AdminCardRow>
              <AdminCardRow label="On hand">{row.quantity}</AdminCardRow>
              <AdminCardRow label="Reserved">{row.reserved}</AdminCardRow>
              <AdminCardRow label="Available">{row.available}</AdminCardRow>
              <AdminCardRow label="Threshold">
                {row.low_stock_threshold}
              </AdminCardRow>
              <AdminCardActions>
                <Button
                  size="sm"
                  variant="outline"
                  onClick={() => setAdjustRow(row)}
                >
                  Adjust
                </Button>
                <Button
                  size="sm"
                  variant="ghost"
                  onClick={() => {
                    setHistoryProduct(row);
                    setMovementsPage(1);
                  }}
                >
                  History
                </Button>
              </AdminCardActions>
            </AdminCard>
          ))}
        </MobileCardList>
        <div className="hidden md:block">
        <div className="overflow-x-auto rounded-xl border border-border bg-card">
          <table className="w-full text-sm">
            <thead>
              <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
                <th className="px-4 py-3 font-medium">Product</th>
                <th className="px-4 py-3 font-medium">SKU</th>
                <th className="px-4 py-3 font-medium">On hand</th>
                <th className="px-4 py-3 font-medium">Reserved</th>
                <th className="px-4 py-3 font-medium">Available</th>
                <th className="px-4 py-3 font-medium">Threshold</th>
                <th className="px-4 py-3 font-medium">Status</th>
                <th className="px-4 py-3 font-medium">Actions</th>
              </tr>
            </thead>
            <tbody>
              {inventory.data.map((row) => (
                <tr
                  key={`${row.product_id}-${row.variant_id ?? "base"}`}
                  className="border-b border-border last:border-0 hover:bg-accent/40"
                >
                  <td className="px-4 py-3">
                    <div className="font-medium">{row.product_name}</div>
                    {row.variant_name && (
                      <div className="text-xs text-muted-foreground">
                        {row.variant_name}
                      </div>
                    )}
                  </td>
                  <td className="px-4 py-3 tabular-nums">{row.sku}</td>
                  <td className="px-4 py-3 tabular-nums">{row.quantity}</td>
                  <td className="px-4 py-3 tabular-nums">{row.reserved}</td>
                  <td className="px-4 py-3 font-medium tabular-nums">
                    {row.available}
                  </td>
                  <td className="px-4 py-3 tabular-nums">
                    {row.low_stock_threshold}
                  </td>
                  <td className="px-4 py-3">
                    <StockStatusBadge
                      available={row.available}
                      threshold={row.low_stock_threshold}
                    />
                  </td>
                  <td className="px-4 py-3">
                    <div className="flex gap-2">
                      <Button
                        size="sm"
                        variant="outline"
                        onClick={() => setAdjustRow(row)}
                      >
                        Adjust
                      </Button>
                      <Button
                        size="sm"
                        variant="ghost"
                        onClick={() => {
                          setHistoryProduct(row);
                          setMovementsPage(1);
                        }}
                      >
                        History
                      </Button>
                    </div>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
        </div>
        </>
      )}

      {historyProduct && (
        <section className="rounded-xl border border-border bg-card">
          <div className="flex items-center justify-between border-b border-border px-5 py-3.5">
            <h2 className="text-base font-semibold">
              Movement history — {historyProduct.product_name}
            </h2>
            <Button
              size="sm"
              variant="ghost"
              onClick={() => setHistoryProduct(null)}
            >
              Close
            </Button>
          </div>
          {movements.isPending ? (
            <TableSkeleton rows={4} cols={4} className="rounded-none border-0" />
          ) : movements.isError ? (
            <p className="px-5 py-6 text-sm text-muted-foreground">
              {adminErrorMessage(movements.error)}
            </p>
          ) : movements.data.items.length === 0 ? (
            <p className="px-5 py-6 text-sm text-muted-foreground">
              No movements recorded for this product yet.
            </p>
          ) : (
            <>
              <div className="px-5 py-4 md:hidden">
                <MobileCardList>
                  {movements.data.items.map((movement) => (
                    <AdminCard key={movement.id}>
                      <AdminCardHeader title={historyProduct.product_name} />
                      <AdminCardRow label="Date">
                        {new Date(movement.created_at).toLocaleString()}
                      </AdminCardRow>
                      <AdminCardRow label="Type">
                        {movement.type.replace(/_/g, " ")}
                      </AdminCardRow>
                      <AdminCardRow label="Change">
                        {movement.quantity > 0
                          ? `+${movement.quantity}`
                          : movement.quantity}
                      </AdminCardRow>
                      <AdminCardRow label="Stock after">
                        {movement.new_quantity}
                      </AdminCardRow>
                      <AdminCardRow label="Reason">
                        {movement.reason}
                      </AdminCardRow>
                    </AdminCard>
                  ))}
                </MobileCardList>
              </div>
              <div className="hidden md:block">
              <div className="overflow-x-auto">
                <table className="w-full text-sm">
                  <thead>
                    <tr className="border-b border-border text-left text-xs uppercase tracking-wide text-muted-foreground">
                      <th className="px-5 py-2.5 font-medium">Date</th>
                      <th className="px-5 py-2.5 font-medium">Type</th>
                      <th className="px-5 py-2.5 font-medium">Change</th>
                      <th className="px-5 py-2.5 font-medium">Stock after</th>
                      <th className="px-5 py-2.5 font-medium">Reason</th>
                    </tr>
                  </thead>
                  <tbody>
                    {movements.data.items.map((movement) => (
                      <tr
                        key={movement.id}
                        className="border-b border-border last:border-0"
                      >
                        <td className="px-5 py-2.5 whitespace-nowrap tabular-nums">
                          {new Date(movement.created_at).toLocaleString()}
                        </td>
                        <td className="px-5 py-2.5 capitalize">
                          {movement.type.replace(/_/g, " ")}
                        </td>
                        <td className="px-5 py-2.5 tabular-nums">
                          {movement.quantity > 0
                            ? `+${movement.quantity}`
                            : movement.quantity}
                        </td>
                        <td className="px-5 py-2.5 tabular-nums">
                          {movement.new_quantity}
                        </td>
                        <td className="px-5 py-2.5">{movement.reason}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
              </div>
              <div className="px-5 py-3">
                <Pagination
                  meta={movements.data.pagination}
                  onPage={setMovementsPage}
                />
              </div>
            </>
          )}
        </section>
      )}

      {adjustRow && (
        <AdjustDialog row={adjustRow} onClose={() => setAdjustRow(null)} />
      )}
    </div>
  );
}
