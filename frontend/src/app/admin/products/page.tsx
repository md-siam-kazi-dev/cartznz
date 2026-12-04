"use client";

import { useState } from "react";
import Link from "next/link";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Plus } from "lucide-react";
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
import { formatUsd } from "@/lib/utils";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { productService } from "@/services/product.service";
import type { ProductStatus } from "@/types/product";
import { cn } from "@/lib/utils";

const STATUS_STYLES: Record<ProductStatus, string> = {
  active: "bg-green-100 text-green-800",
  draft: "bg-gray-100 text-gray-700",
  archived: "bg-red-100 text-red-800",
};

export function StatusBadge({ status }: { status: ProductStatus }) {
  return (
    <span
      className={cn(
        "inline-flex rounded-full px-2 py-0.5 text-xs font-medium capitalize",
        STATUS_STYLES[status],
      )}
    >
      {status}
    </span>
  );
}

export default function AdminProductsPage() {
  const queryClient = useQueryClient();
  const [search, setSearch] = useState("");
  const [status, setStatus] = useState<"" | ProductStatus>("");
  const [page, setPage] = useState(1);

  const products = useQuery({
    queryKey: ["admin", "products", { search, status, page }],
    queryFn: () =>
      productService.adminList({
        q: search || undefined,
        status: status || undefined,
        page,
        limit: 20,
      }),
  });
  const lowStock = useQuery({
    queryKey: ["admin", "low-stock"],
    queryFn: () => productService.lowStock(),
  });

  async function onArchive(id: string, name: string) {
    if (!window.confirm(`Archive “${name}”? It will no longer be sold.`)) return;
    try {
      await productService.adminArchive(id);
      toast.success(`Archived ${name}`);
      queryClient.invalidateQueries({ queryKey: ["admin", "products"] });
    } catch (error) {
      toast.error(adminErrorMessage(error));
    }
  }

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="text-2xl font-semibold tracking-tight">Products</h1>
        <Button asChild>
          <Link href="/admin/products/new">
            <Plus /> Add product
          </Link>
        </Button>
      </div>

      <div className="flex flex-wrap gap-3">
        <input
          type="search"
          value={search}
          onChange={(e) => {
            setSearch(e.target.value);
            setPage(1);
          }}
          placeholder="Search name or SKU…"
          aria-label="Search products"
          className="h-10 w-64 rounded-md border border-input bg-background px-3 text-sm"
        />
        <select
          value={status}
          onChange={(e) => {
            setStatus(e.target.value as "" | ProductStatus);
            setPage(1);
          }}
          aria-label="Filter by status"
          className="h-10 rounded-md border border-input bg-background px-3 text-sm"
        >
          <option value="">All statuses</option>
          <option value="draft">Draft</option>
          <option value="active">Active</option>
          <option value="archived">Archived</option>
        </select>
      </div>

      {products.isPending ? (
        <TableSkeleton rows={8} cols={6} />
      ) : products.isError ? (
        <EmptyState
          title="Could not load products"
          description={adminErrorMessage(products.error)}
        />
      ) : products.data.items.length === 0 ? (
        <EmptyState
          title="No products found"
          description="Try a different search, or add the first product."
        />
      ) : (
        <>
          <MobileCardList>
            {products.data.items.map((p) => {
              const stock = p.has_variants
                ? p.variants.reduce(
                    (sum, v) =>
                      sum +
                      (v.inventory.track_inventory
                        ? Math.max(0, v.inventory.quantity - v.inventory.reserved)
                        : 0),
                    0,
                  )
                : p.inventory.quantity - p.inventory.reserved;
              return (
                <AdminCard key={p.id}>
                  <AdminCardHeader
                    title={p.name}
                    badge={<StatusBadge status={p.status} />}
                  />
                  <AdminCardRow label="SKU">{p.sku}</AdminCardRow>
                  <AdminCardRow label="Price">{formatUsd(p.price)}</AdminCardRow>
                  <AdminCardRow label="Stock">{stock}</AdminCardRow>
                  <AdminCardActions>
                    <Button asChild variant="outline" size="sm">
                      <Link href={`/admin/products/${p.id}/edit`}>Edit</Link>
                    </Button>
                    {p.status !== "archived" && (
                      <Button
                        variant="ghost"
                        size="sm"
                        onClick={() => onArchive(p.id, p.name)}
                      >
                        Archive
                      </Button>
                    )}
                  </AdminCardActions>
                </AdminCard>
              );
            })}
          </MobileCardList>
          <div className="hidden md:block">
          <div className="overflow-x-auto rounded-xl border border-border">
            <table className="w-full text-left text-sm">
              <thead className="bg-muted/60 text-xs uppercase tracking-wide text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-medium">Product</th>
                  <th className="px-4 py-3 font-medium">SKU</th>
                  <th className="px-4 py-3 font-medium">Price</th>
                  <th className="px-4 py-3 font-medium">Stock</th>
                  <th className="px-4 py-3 font-medium">Status</th>
                  <th className="px-4 py-3 font-medium">Actions</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border">
                {products.data.items.map((p) => {
                  const stock = p.has_variants
                    ? p.variants.reduce(
                        (sum, v) =>
                          sum +
                          (v.inventory.track_inventory
                            ? Math.max(0, v.inventory.quantity - v.inventory.reserved)
                            : 0),
                        0,
                      )
                    : p.inventory.quantity - p.inventory.reserved;
                  const primary = p.images.find((i) => i.is_primary) ?? p.images[0];
                  return (
                    <tr key={p.id}>
                      <td className="px-4 py-3">
                        <span className="flex items-center gap-3">
                          {primary && (
                            // eslint-disable-next-line @next/next/no-img-element
                            <img
                              src={primary.url}
                              alt={primary.alt}
                              className="h-10 w-10 rounded-md object-cover"
                            />
                          )}
                          <span className="font-medium">{p.name}</span>
                        </span>
                      </td>
                      <td className="px-4 py-3 tabular-nums">{p.sku}</td>
                      <td className="px-4 py-3 tabular-nums">{formatUsd(p.price)}</td>
                      <td className="px-4 py-3 tabular-nums">{stock}</td>
                      <td className="px-4 py-3">
                        <StatusBadge status={p.status} />
                      </td>
                      <td className="px-4 py-3">
                        <span className="flex gap-2">
                          <Button asChild variant="outline" size="sm">
                            <Link href={`/admin/products/${p.id}/edit`}>Edit</Link>
                          </Button>
                          {p.status !== "archived" && (
                            <Button
                              variant="ghost"
                              size="sm"
                              onClick={() => onArchive(p.id, p.name)}
                            >
                              Archive
                            </Button>
                          )}
                        </span>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
          </div>
          {products.data.pagination.total_pages > 1 && (
            <div className="flex items-center gap-3">
              <Button
                variant="outline"
                size="sm"
                disabled={page <= 1}
                onClick={() => setPage((p) => p - 1)}
              >
                Previous
              </Button>
              <span className="text-sm text-muted-foreground">
                Page {products.data.pagination.page} of{" "}
                {products.data.pagination.total_pages}
              </span>
              <Button
                variant="outline"
                size="sm"
                disabled={page >= products.data.pagination.total_pages}
                onClick={() => setPage((p) => p + 1)}
              >
                Next
              </Button>
            </div>
          )}
        </>
      )}

      {lowStock.data && lowStock.data.length > 0 && (
        <section className="rounded-xl border border-border p-4">
          <h2 className="mb-3 text-base font-semibold">
            Low stock ({lowStock.data.length})
          </h2>
          <ul className="flex flex-col gap-1.5 text-sm">
            {lowStock.data.map((entry) => (
              <li
                key={`${entry.product_id}:${entry.variant_id ?? ""}`}
                className="flex flex-wrap justify-between gap-2"
              >
                <span>
                  {entry.product_name}
                  {entry.variant_name ? ` — ${entry.variant_name}` : ""}{" "}
                  <span className="text-muted-foreground">({entry.sku})</span>
                </span>
                <span className="tabular-nums text-warning">
                  {entry.available} available (threshold {entry.low_stock_threshold})
                </span>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}
