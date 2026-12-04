"use client";

import { useState } from "react";
import Link from "next/link";
import { useQuery } from "@tanstack/react-query";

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
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { formatUsd } from "@/lib/utils";
import { adminService } from "@/services/admin.service";
import { cn } from "@/lib/utils";

const inputClass =
  "h-10 rounded-md border border-input bg-background px-3 text-sm";

export default function AdminCustomersPage() {
  const [search, setSearch] = useState("");
  const [activeFilter, setActiveFilter] = useState("");
  const [page, setPage] = useState(1);

  const customers = useQuery({
    queryKey: ["admin", "customers", { search, activeFilter, page }],
    queryFn: () =>
      adminService.listCustomers({
        q: search || undefined,
        is_active: activeFilter === "" ? undefined : activeFilter === "active",
        page,
        limit: 20,
      }),
  });

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-2xl font-semibold tracking-tight">Customers</h1>

      <div className="flex flex-wrap gap-3">
        <input
          type="search"
          value={search}
          onChange={(e) => {
            setSearch(e.target.value);
            setPage(1);
          }}
          placeholder="Search name, email, phone…"
          aria-label="Search customers"
          className={`${inputClass} w-72`}
        />
        <select
          value={activeFilter}
          onChange={(e) => {
            setActiveFilter(e.target.value);
            setPage(1);
          }}
          aria-label="Filter by account status"
          className={inputClass}
        >
          <option value="">All accounts</option>
          <option value="active">Active</option>
          <option value="blocked">Blocked</option>
        </select>
      </div>

      {customers.isPending ? (
        <TableSkeleton rows={8} cols={5} />
      ) : customers.isError ? (
        <EmptyState
          title="Could not load customers"
          description={adminErrorMessage(customers.error)}
        />
      ) : customers.data.items.length === 0 ? (
        <EmptyState
          title="No customers found"
          description="Try a different search or filter."
        />
      ) : (
        <>
          <MobileCardList>
            {customers.data.items.map((customer) => (
              <AdminCard key={customer.id}>
                <AdminCardHeader
                  title={customer.name}
                  badge={
                    <span
                      className={cn(
                        "inline-flex items-center whitespace-nowrap rounded-full border px-2 py-0.5 text-xs font-medium",
                        customer.is_active
                          ? "border-green-200 bg-green-50 text-green-900"
                          : "border-red-200 bg-red-50 text-red-900",
                      )}
                    >
                      {customer.is_active ? "Active" : "Blocked"}
                    </span>
                  }
                />
                <AdminCardRow label="Email">{customer.email}</AdminCardRow>
                <AdminCardRow label="Joined">
                  {new Date(customer.created_at).toLocaleDateString()}
                </AdminCardRow>
                <AdminCardRow label="Orders">{customer.order_count}</AdminCardRow>
                <AdminCardRow label="Total spent">
                  {formatUsd(customer.total_spent)}
                </AdminCardRow>
                <AdminCardActions>
                  <Button asChild variant="outline" size="sm">
                    <Link href={`/admin/customers/${customer.id}`}>View</Link>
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
                  <th className="px-4 py-3 font-medium">Customer</th>
                  <th className="px-4 py-3 font-medium">Joined</th>
                  <th className="px-4 py-3 font-medium">Orders</th>
                  <th className="px-4 py-3 font-medium">Total spent</th>
                  <th className="px-4 py-3 font-medium">Account</th>
                </tr>
              </thead>
              <tbody>
                {customers.data.items.map((customer) => (
                  <tr
                    key={customer.id}
                    className="border-b border-border last:border-0 hover:bg-accent/40"
                  >
                    <td className="px-4 py-3">
                      <Link
                        href={`/admin/customers/${customer.id}`}
                        className="font-medium hover:underline"
                      >
                        {customer.name}
                      </Link>
                      <div className="text-xs text-muted-foreground">
                        {customer.email}
                      </div>
                    </td>
                    <td className="px-4 py-3 tabular-nums">
                      {new Date(customer.created_at).toLocaleDateString()}
                    </td>
                    <td className="px-4 py-3 tabular-nums">
                      {customer.order_count}
                    </td>
                    <td className="px-4 py-3 font-medium tabular-nums">
                      {formatUsd(customer.total_spent)}
                    </td>
                    <td className="px-4 py-3">
                      <span
                        className={cn(
                          "inline-flex items-center whitespace-nowrap rounded-full border px-2 py-0.5 text-xs font-medium",
                          customer.is_active
                            ? "border-green-200 bg-green-50 text-green-900"
                            : "border-red-200 bg-red-50 text-red-900",
                        )}
                      >
                        {customer.is_active ? "Active" : "Blocked"}
                      </span>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          </div>
          <Pagination meta={customers.data.pagination} onPage={setPage} />
        </>
      )}
    </div>
  );
}
