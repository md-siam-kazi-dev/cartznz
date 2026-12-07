"use client";

import { useState } from "react";
import Link from "next/link";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { KeyRound, RefreshCw, Search } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/shared/empty-state";
import { Button } from "@/components/ui/button";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { formatUsd } from "@/lib/utils";
import { categoryService } from "@/services/category.service";
import { cjService } from "@/services/cj.service";
import type { CjCategoryNode, CjSearchItem } from "@/types/cj";

const inputClass =
  "h-10 w-full rounded-md border border-input bg-background px-3 text-sm";
const sectionClass = "rounded-xl border border-border bg-card px-5 py-5";

/** Flatten the CJ category tree into indented select options.
 * Nodes without an id (some upper levels) render as disabled
 * group labels — only id-bearing nodes can filter a search. */
function flattenCategories(
  nodes: CjCategoryNode[],
  depth = 0,
): { id: string | null; label: string }[] {
  return nodes.flatMap((node) => [
    { id: node.id, label: `${"— ".repeat(depth)}${node.name}` },
    ...flattenCategories(node.children, depth + 1),
  ]);
}

/**
 * Live CJ stock for one imported product: per variant, per
 * warehouse (total / CJ-held / factory-held). One backend call per
 * open; the refresh button re-fetches on demand.
 */
function CjStockPanel({ productId }: { productId: string }) {
  const stock = useQuery({
    queryKey: ["admin", "cj", "stock", productId],
    queryFn: () => cjService.productStock(productId),
  });
  if (stock.isLoading) {
    return <p className="text-sm text-muted-foreground">Loading CJ stock…</p>;
  }
  if (stock.isError) {
    return (
      <p className="text-sm text-destructive">
        {adminErrorMessage(stock.error)}
      </p>
    );
  }
  const data = stock.data;
  if (!data) return null;
  return (
    <div className="flex flex-col gap-3 border-t border-border pt-3">
      <div className="flex items-center justify-between gap-2">
        <p className="text-sm font-medium">
          CJ stock — {data.total} total
        </p>
        <Button
          type="button"
          variant="outline"
          size="sm"
          onClick={() => stock.refetch()}
          disabled={stock.isFetching}
        >
          <RefreshCw className="size-3.5" />
          {stock.isFetching ? "Refreshing…" : "Refresh"}
        </Button>
      </div>
      {data.variants.length === 0 ? (
        <p className="text-sm text-muted-foreground">
          CJ reports no stock rows for this product.
        </p>
      ) : (
        data.variants.map((variant) => (
          <div key={variant.cj_variant_id || variant.sku} className="text-sm">
            <p className="font-medium">
              {variant.name || variant.sku || variant.cj_variant_id}
              {variant.name && variant.sku ? (
                <span className="font-normal text-muted-foreground">
                  {" "}
                  · {variant.sku}
                </span>
              ) : null}
              <span className="font-normal text-muted-foreground">
                {" "}
                — {variant.total} in stock
              </span>
            </p>
            {variant.warehouses.length > 0 ? (
              <ul className="pt-1 pl-4 text-muted-foreground">
                {variant.warehouses.map((row, index) => (
                  <li key={index}>
                    {row.warehouse_name ?? row.country_code ?? "Warehouse"}:{" "}
                    {row.total} (CJ {row.cj_inventory} · factory{" "}
                    {row.factory_inventory})
                  </li>
                ))}
              </ul>
            ) : (
              <p className="pl-4 text-muted-foreground">
                No warehouse stock reported.
              </p>
            )}
          </div>
        ))
      )}
    </div>
  );
}

/**
 * CJ Dropshipping import (admin). The CJ API key is managed on this
 * page: it is sent once to the backend via a Server Action and
 * stored encrypted server-side; this page only ever sees the masked
 * tail. Products import as drafts priced at CJ cost + 50%.
 */
export default function AdminCjImportPage() {
  const queryClient = useQueryClient();
  const [apiKey, setApiKey] = useState("");
  const [savingKey, setSavingKey] = useState(false);
  const [removingKey, setRemovingKey] = useState(false);
  const [keyword, setKeyword] = useState("");
  const [submittedQuery, setSubmittedQuery] = useState("");
  const [categoryId, setCategoryId] = useState("");
  const [cjCategoryId, setCjCategoryId] = useState("");
  const [submittedCjCategory, setSubmittedCjCategory] = useState("");
  const [importingId, setImportingId] = useState<string | null>(null);
  const [syncing, setSyncing] = useState(false);
  const [stockOpenId, setStockOpenId] = useState<string | null>(null);

  const settings = useQuery({
    queryKey: ["admin", "cj", "settings"],
    queryFn: () => cjService.getSettings(),
  });
  const configured = settings.data?.configured ?? false;

  const categories = useQuery({
    queryKey: ["admin", "categories"],
    queryFn: () => categoryService.adminList(),
  });

  const cjCategories = useQuery({
    queryKey: ["admin", "cj", "categories"],
    queryFn: () => cjService.categories(),
    enabled: configured,
  });

  const cjWarehouses = useQuery({
    queryKey: ["admin", "cj", "warehouses"],
    queryFn: () => cjService.warehouses(),
    enabled: configured,
  });

  const results = useQuery({
    queryKey: ["admin", "cj", "search", submittedQuery, submittedCjCategory],
    queryFn: () =>
      cjService.search({
        q: submittedQuery || undefined,
        size: 20,
        category_id: submittedCjCategory || undefined,
      }),
    enabled:
      configured && (submittedQuery.length > 0 || submittedCjCategory !== ""),
  });

  async function onSaveKey() {
    if (!apiKey.trim()) {
      toast.error("Paste your CJ API key first");
      return;
    }
    setSavingKey(true);
    try {
      await cjService.updateSettings(apiKey.trim());
      setApiKey("");
      toast.success("CJ API key saved");
      queryClient.invalidateQueries({ queryKey: ["admin", "cj"] });
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setSavingKey(false);
    }
  }

  async function onRemoveKey() {
    if (!window.confirm("Remove the CJ API key? CJ search, import and sync will stop working until a new key is saved.")) {
      return;
    }
    setRemovingKey(true);
    try {
      await cjService.deleteSettings();
      toast.success("CJ API key removed");
      queryClient.invalidateQueries({ queryKey: ["admin", "cj"] });
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setRemovingKey(false);
    }
  }

  async function onImport(item: CjSearchItem) {
    if (!categoryId) {
      toast.error("Choose a category for the imported product first");
      return;
    }
    setImportingId(item.cj_product_id);
    try {
      const product = await cjService.import({
        cj_product_id: item.cj_product_id,
        category_id: categoryId,
      });
      toast.success(`Imported “${item.name}” as a draft`);
      queryClient.setQueryData<CjSearchItem[]>(
        ["admin", "cj", "search", submittedQuery, submittedCjCategory],
        (old) =>
          old?.map((row) =>
            row.cj_product_id === item.cj_product_id
              ? { ...row, imported_product_id: product.id }
              : row,
          ),
      );
      queryClient.invalidateQueries({ queryKey: ["admin", "products"] });
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setImportingId(null);
    }
  }

  async function onSyncAll() {
    setSyncing(true);
    try {
      const summary = await cjService.syncAll();
      if (summary.failed === 0) {
        toast.success(`Synced ${summary.succeeded} imported product(s) from CJ`);
      } else {
        toast.warning(
          `Sync finished: ${summary.succeeded} ok, ${summary.failed} failed`,
        );
      }
      queryClient.invalidateQueries({ queryKey: ["admin", "products"] });
    } catch (error) {
      toast.error(adminErrorMessage(error));
    } finally {
      setSyncing(false);
    }
  }

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="text-2xl font-semibold tracking-tight">CJ Import</h1>
        <Button
          type="button"
          variant="outline"
          onClick={onSyncAll}
          disabled={!configured || syncing}
        >
          <RefreshCw className="size-4" />
          {syncing ? "Syncing…" : "Sync all imported"}
        </Button>
      </div>

      {/* CJ connection -------------------------------------------------- */}
      <section className={sectionClass}>
        <div className="flex items-center gap-2">
          <KeyRound className="size-4 text-muted-foreground" />
          <h2 className="text-base font-semibold">CJ connection</h2>
        </div>
        {settings.isLoading ? (
          <p className="pt-3 text-sm text-muted-foreground">Loading…</p>
        ) : settings.isError ? (
          <p className="pt-3 text-sm text-destructive">
            Could not load the CJ connection status.
          </p>
        ) : configured ? (
          <div className="flex flex-col gap-3 pt-3">
            <p className="text-sm text-muted-foreground">
              Connected. API key{" "}
              <span className="font-medium text-foreground">
                {settings.data?.masked ?? "••••"}
              </span>{" "}
              — the full key is stored encrypted on the server and is never
              shown again.
            </p>
            <div className="flex flex-wrap items-center gap-2">
              <input
                type="password"
                autoComplete="off"
                placeholder="Paste a new key to replace the current one"
                value={apiKey}
                onChange={(e) => setApiKey(e.target.value)}
                className="h-10 w-full max-w-md rounded-md border border-input bg-background px-3 text-sm"
              />
              <Button type="button" onClick={onSaveKey} disabled={savingKey}>
                {savingKey ? "Saving…" : "Replace key"}
              </Button>
              <Button
                type="button"
                variant="outline"
                onClick={onRemoveKey}
                disabled={removingKey}
              >
                {removingKey ? "Removing…" : "Remove"}
              </Button>
            </div>
            {(cjWarehouses.data ?? []).length > 0 ? (
              <p className="text-sm text-muted-foreground">
                <span className="font-medium text-foreground">
                  Ships from:{" "}
                </span>
                {(cjWarehouses.data ?? [])
                  .map(
                    (warehouse) =>
                      `${warehouse.name}${warehouse.country_code ? ` (${warehouse.country_code})` : ""}${warehouse.disabled ? " — unavailable" : ""}`,
                  )
                  .join(" · ")}
              </p>
            ) : null}
          </div>
        ) : (
          <div className="flex flex-col gap-3 pt-3">
            <p className="text-sm text-muted-foreground">
              Not connected. Create an API key in CJ (My CJ → Authorization →
              API) and paste it here. It is stored encrypted on the server —
              search, import and sync stay disabled until a key is saved.
            </p>
            <div className="flex flex-wrap items-center gap-2">
              <input
                type="password"
                autoComplete="off"
                placeholder="CJ API key"
                value={apiKey}
                onChange={(e) => setApiKey(e.target.value)}
                className="h-10 w-full max-w-md rounded-md border border-input bg-background px-3 text-sm"
              />
              <Button type="button" onClick={onSaveKey} disabled={savingKey}>
                {savingKey ? "Saving…" : "Save key"}
              </Button>
            </div>
          </div>
        )}
      </section>

      {/* Search + import -------------------------------------------------- */}
      <section className="flex flex-col gap-4">
        <form
          className="flex flex-wrap items-center gap-2"
          onSubmit={(e) => {
            e.preventDefault();
            setSubmittedQuery(keyword.trim());
            setSubmittedCjCategory(cjCategoryId);
          }}
        >
          <div className="min-w-52 flex-1">
            <input
              type="search"
              placeholder={
                configured
                  ? "Search CJ products (e.g. balaclava)"
                  : "Save a CJ API key above to search"
              }
              value={keyword}
              onChange={(e) => setKeyword(e.target.value)}
              disabled={!configured}
              className={inputClass}
            />
          </div>
          <select
            aria-label="CJ category filter"
            value={cjCategoryId}
            onChange={(e) => setCjCategoryId(e.target.value)}
            disabled={!configured}
            className="h-10 max-w-56 rounded-md border border-input bg-background px-3 text-sm"
          >
            <option value="">All CJ categories</option>
            {flattenCategories(cjCategories.data ?? []).map((option, index) =>
              option.id ? (
                <option key={option.id} value={option.id}>
                  {option.label}
                </option>
              ) : (
                <option key={`group-${index}`} value="" disabled>
                  {option.label}
                </option>
              ),
            )}
          </select>
          <select
            aria-label="Import category"
            value={categoryId}
            onChange={(e) => setCategoryId(e.target.value)}
            disabled={!configured}
            className="h-10 rounded-md border border-input bg-background px-3 text-sm"
          >
            <option value="">Choose category…</option>
            {(categories.data ?? []).map((category) => (
              <option key={category.id} value={category.id}>
                {category.name}
              </option>
            ))}
          </select>
          <Button type="submit" disabled={!configured}>
            <Search className="size-4" />
            Search CJ
          </Button>
        </form>

        {!configured ? (
          <EmptyState
            title="CJ is not connected"
            description="Save your CJ API key in the connection card above, then search and import products here. Imports land as drafts priced at CJ cost + 50%."
          />
        ) : results.isLoading ? (
          <p className="text-sm text-muted-foreground">Searching CJ…</p>
        ) : results.isError ? (
          <p className="text-sm text-destructive">
            {adminErrorMessage(results.error)}
          </p>
        ) : (submittedQuery || submittedCjCategory) &&
          (results.data ?? []).length === 0 ? (
          <EmptyState
            title="No CJ products found"
            description={
              submittedQuery
                ? `Nothing matched “${submittedQuery}”. Try a broader keyword.`
                : "Nothing in this CJ category matched. Try another category."
            }
          />
        ) : (
          <div className="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3">
            {(results.data ?? []).map((item) => (
              <article
                key={item.cj_product_id}
                className="flex flex-col gap-3 rounded-xl border border-border bg-card p-4"
              >
                {item.image ? (
                  // CJ image URLs are supplier CDN links; plain img like
                  // the storefront product cards.
                  <img
                    src={item.image}
                    alt={item.name}
                    className="h-40 w-full rounded-md object-cover"
                    loading="lazy"
                  />
                ) : (
                  <div className="flex h-40 w-full items-center justify-center rounded-md bg-muted text-sm text-muted-foreground">
                    No image
                  </div>
                )}
                <h3 className="line-clamp-2 text-sm font-medium">{item.name}</h3>
                <dl className="grid grid-cols-3 gap-2 text-sm">
                  <div>
                    <dt className="text-xs text-muted-foreground">CJ cost</dt>
                    <dd className="font-medium">{formatUsd(item.cost_cents)}</dd>
                  </div>
                  <div>
                    <dt className="text-xs text-muted-foreground">
                      Your price (+50%)
                    </dt>
                    <dd className="font-medium">
                      {formatUsd(item.sell_price_cents)}
                    </dd>
                  </div>
                  <div>
                    <dt className="text-xs text-muted-foreground">Stock</dt>
                    <dd className="font-medium">{item.stock}</dd>
                  </div>
                </dl>
                {item.imported_product_id ? (
                  <>
                    <p className="text-sm">
                      <span className="mr-2 inline-flex rounded-full bg-green-100 px-2 py-0.5 text-xs font-medium text-green-800">
                        Imported
                      </span>
                      <Link
                        href={`/admin/products/${item.imported_product_id}/edit`}
                        className="text-sm font-medium underline underline-offset-4"
                      >
                        Open draft
                      </Link>
                      <button
                        type="button"
                        className="ml-3 text-sm font-medium underline underline-offset-4"
                        onClick={() =>
                          setStockOpenId(
                            stockOpenId === item.imported_product_id
                              ? null
                              : item.imported_product_id,
                          )
                        }
                      >
                        {stockOpenId === item.imported_product_id
                          ? "Hide CJ stock"
                          : "CJ stock"}
                      </button>
                    </p>
                    {stockOpenId === item.imported_product_id ? (
                      <CjStockPanel productId={item.imported_product_id} />
                    ) : null}
                  </>
                ) : (
                  <Button
                    type="button"
                    onClick={() => onImport(item)}
                    disabled={importingId === item.cj_product_id}
                  >
                    {importingId === item.cj_product_id
                      ? "Importing…"
                      : "Import as draft"}
                  </Button>
                )}
              </article>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
