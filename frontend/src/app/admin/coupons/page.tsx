"use client";

import { useState } from "react";
import { useForm, useWatch } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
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
import { Pagination } from "@/components/admin/pagination";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { formatUsd } from "@/lib/utils";
import {
  couponFormSchema,
  type CouponFormValues,
} from "@/schemas/coupon";
import { adminService } from "@/services/admin.service";
import type { Coupon, CouponInput } from "@/types/admin";
import { cn } from "@/lib/utils";

const inputClass =
  "h-10 w-full rounded-md border border-input bg-background px-3 text-sm";
const labelClass = "flex flex-col gap-1 text-sm font-medium";
const errorClass = "text-sm font-normal text-destructive";

function toCents(dollars: string | undefined): number | null {
  if (!dollars || dollars.trim() === "") return null;
  return Math.round(Number(dollars) * 100);
}

function toInt(raw: string | undefined): number | null {
  if (!raw || raw.trim() === "") return null;
  return Number(raw);
}

function centsToDollars(cents: number | null): string {
  return cents === null ? "" : (cents / 100).toFixed(2);
}

/** RFC 3339 (UTC) -> `datetime-local` value in local time. */
function toLocalInput(iso: string | null): string {
  if (!iso) return "";
  const d = new Date(iso);
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}`;
}

function formDefaults(coupon?: Coupon): CouponFormValues {
  if (!coupon) {
    return {
      code: "",
      description: "",
      discount_type: "percentage",
      discount_value: "",
      minimum_order_amount: "",
      maximum_discount_amount: "",
      usage_limit: "",
      per_user_limit: "",
      starts_at: "",
      expires_at: "",
      is_active: true,
    };
  }
  return {
    code: coupon.code,
    description: coupon.description,
    discount_type: coupon.discount_type,
    discount_value:
      coupon.discount_type === "percentage"
        ? String(coupon.discount_value)
        : (coupon.discount_value / 100).toFixed(2),
    minimum_order_amount: centsToDollars(coupon.minimum_order_amount),
    maximum_discount_amount: centsToDollars(coupon.maximum_discount_amount),
    usage_limit: coupon.usage_limit?.toString() ?? "",
    per_user_limit: coupon.per_user_limit?.toString() ?? "",
    starts_at: toLocalInput(coupon.starts_at),
    expires_at: toLocalInput(coupon.expires_at),
    is_active: coupon.is_active,
  };
}

function toInput(values: CouponFormValues): CouponInput {
  return {
    code: values.code.trim().toUpperCase(),
    description: values.description?.trim() ?? "",
    discount_type: values.discount_type,
    discount_value:
      values.discount_type === "percentage"
        ? Number(values.discount_value)
        : Math.round(Number(values.discount_value) * 100),
    minimum_order_amount: toCents(values.minimum_order_amount),
    maximum_discount_amount: toCents(values.maximum_discount_amount),
    usage_limit: toInt(values.usage_limit),
    per_user_limit: toInt(values.per_user_limit),
    starts_at: values.starts_at ? new Date(values.starts_at).toISOString() : null,
    expires_at: values.expires_at ? new Date(values.expires_at).toISOString() : null,
    is_active: values.is_active,
  };
}

function CouponForm({
  coupon,
  onDone,
}: {
  coupon?: Coupon;
  onDone: () => void;
}) {
  const queryClient = useQueryClient();
  const form = useForm<CouponFormValues>({
    resolver: zodResolver(couponFormSchema),
    defaultValues: formDefaults(coupon),
  });
  const discountType = useWatch({
    control: form.control,
    name: "discount_type",
  });
  const errors = form.formState.errors;

  async function onSubmit(values: CouponFormValues) {
    try {
      if (coupon) {
        await adminService.updateCoupon(coupon.id, toInput(values));
        toast.success(`Coupon ${values.code.toUpperCase()} updated`);
      } else {
        await adminService.createCoupon(toInput(values));
        toast.success(`Coupon ${values.code.toUpperCase()} created`);
      }
      queryClient.invalidateQueries({ queryKey: ["admin", "coupons"] });
      onDone();
    } catch (error) {
      toast.error(adminErrorMessage(error));
    }
  }

  return (
    <form
      onSubmit={form.handleSubmit(onSubmit)}
      className="rounded-xl border border-border bg-card px-5 py-5"
      aria-label={coupon ? `Edit coupon ${coupon.code}` : "Create coupon"}
    >
      <h2 className="text-base font-semibold">
        {coupon ? `Edit coupon ${coupon.code}` : "New coupon"}
      </h2>
      <div className="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
        <label className={labelClass}>
          Code
          <input
            {...form.register("code")}
            placeholder="WELCOME10"
            className={`${inputClass} uppercase`}
          />
          {errors.code && <span className={errorClass}>{errors.code.message}</span>}
        </label>
        <label className={labelClass}>
          Discount type
          <select {...form.register("discount_type")} className={inputClass}>
            <option value="percentage">Percentage (%)</option>
            <option value="fixed">Fixed amount ($)</option>
          </select>
        </label>
        <label className={labelClass}>
          {discountType === "percentage" ? "Discount percent" : "Discount amount ($)"}
          <input
            {...form.register("discount_value")}
            inputMode="decimal"
            placeholder={discountType === "percentage" ? "10" : "5.00"}
            className={inputClass}
          />
          {errors.discount_value && (
            <span className={errorClass}>{errors.discount_value.message}</span>
          )}
        </label>
        <label className={labelClass}>
          Description
          <input {...form.register("description")} className={inputClass} />
        </label>
        <label className={labelClass}>
          Minimum order ($, optional)
          <input
            {...form.register("minimum_order_amount")}
            inputMode="decimal"
            className={inputClass}
          />
          {errors.minimum_order_amount && (
            <span className={errorClass}>{errors.minimum_order_amount.message}</span>
          )}
        </label>
        <label className={labelClass}>
          Max discount ($, percentage only)
          <input
            {...form.register("maximum_discount_amount")}
            inputMode="decimal"
            className={inputClass}
          />
          {errors.maximum_discount_amount && (
            <span className={errorClass}>
              {errors.maximum_discount_amount.message}
            </span>
          )}
        </label>
        <label className={labelClass}>
          Usage limit (optional)
          <input
            {...form.register("usage_limit")}
            inputMode="numeric"
            className={inputClass}
          />
          {errors.usage_limit && (
            <span className={errorClass}>{errors.usage_limit.message}</span>
          )}
        </label>
        <label className={labelClass}>
          Per-user limit (optional)
          <input
            {...form.register("per_user_limit")}
            inputMode="numeric"
            className={inputClass}
          />
          {errors.per_user_limit && (
            <span className={errorClass}>{errors.per_user_limit.message}</span>
          )}
        </label>
        <label className={labelClass}>
          Starts at (optional)
          <input
            type="datetime-local"
            {...form.register("starts_at")}
            className={inputClass}
          />
        </label>
        <label className={labelClass}>
          Expires at (optional)
          <input
            type="datetime-local"
            {...form.register("expires_at")}
            className={inputClass}
          />
          {errors.expires_at && (
            <span className={errorClass}>{errors.expires_at.message}</span>
          )}
        </label>
        <label className="flex items-center gap-2 self-end pb-2 text-sm font-medium">
          <input type="checkbox" {...form.register("is_active")} />
          Active
        </label>
      </div>
      <div className="mt-5 flex gap-2">
        <Button type="submit" disabled={form.formState.isSubmitting}>
          {form.formState.isSubmitting
            ? "Saving…"
            : coupon
              ? "Save changes"
              : "Create coupon"}
        </Button>
        <Button type="button" variant="outline" onClick={onDone}>
          Cancel
        </Button>
      </div>
    </form>
  );
}

export default function AdminCouponsPage() {
  const queryClient = useQueryClient();
  const [search, setSearch] = useState("");
  const [activeFilter, setActiveFilter] = useState("");
  const [page, setPage] = useState(1);
  const [creating, setCreating] = useState(false);
  const [editing, setEditing] = useState<Coupon | null>(null);

  const coupons = useQuery({
    queryKey: ["admin", "coupons", { search, activeFilter, page }],
    queryFn: () =>
      adminService.listCoupons({
        q: search || undefined,
        is_active: activeFilter === "" ? undefined : activeFilter === "active",
        page,
        limit: 20,
      }),
  });

  async function onToggleActive(coupon: Coupon) {
    try {
      await adminService.updateCoupon(coupon.id, {
        is_active: !coupon.is_active,
      });
      toast.success(
        coupon.is_active
          ? `Coupon ${coupon.code} deactivated`
          : `Coupon ${coupon.code} activated`,
      );
      queryClient.invalidateQueries({ queryKey: ["admin", "coupons"] });
    } catch (error) {
      toast.error(adminErrorMessage(error));
    }
  }

  async function onDelete(coupon: Coupon) {
    if (
      !window.confirm(
        `Delete coupon ${coupon.code}? This only works if it has never been used.`,
      )
    ) {
      return;
    }
    try {
      await adminService.deleteCoupon(coupon.id);
      toast.success(`Coupon ${coupon.code} deleted`);
      queryClient.invalidateQueries({ queryKey: ["admin", "coupons"] });
    } catch (error) {
      // The backend 409 (used coupons must be deactivated) is surfaced as-is.
      toast.error(adminErrorMessage(error));
    }
  }

  return (
    <div className="flex flex-col gap-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="text-2xl font-semibold tracking-tight">Coupons</h1>
        <Button
          onClick={() => {
            setCreating((v) => !v);
            setEditing(null);
          }}
        >
          <Plus /> New coupon
        </Button>
      </div>

      {creating && <CouponForm onDone={() => setCreating(false)} />}
      {editing && (
        <CouponForm
          key={editing.id}
          coupon={editing}
          onDone={() => setEditing(null)}
        />
      )}

      <div className="flex flex-wrap gap-3">
        <input
          type="search"
          value={search}
          onChange={(e) => {
            setSearch(e.target.value);
            setPage(1);
          }}
          placeholder="Search by code…"
          aria-label="Search coupons"
          className="h-10 w-64 rounded-md border border-input bg-background px-3 text-sm"
        />
        <select
          value={activeFilter}
          onChange={(e) => {
            setActiveFilter(e.target.value);
            setPage(1);
          }}
          aria-label="Filter by active state"
          className="h-10 rounded-md border border-input bg-background px-3 text-sm"
        >
          <option value="">All coupons</option>
          <option value="active">Active</option>
          <option value="inactive">Inactive</option>
        </select>
      </div>

      {coupons.isPending ? (
        <TableSkeleton rows={8} cols={6} />
      ) : coupons.isError ? (
        <EmptyState
          title="Could not load coupons"
          description={adminErrorMessage(coupons.error)}
        />
      ) : coupons.data.items.length === 0 ? (
        <EmptyState
          title="No coupons found"
          description="Create the first coupon, or try a different search."
        />
      ) : (
        <>
          <MobileCardList>
            {coupons.data.items.map((coupon) => (
              <AdminCard key={coupon.id}>
                <AdminCardHeader
                  title={coupon.code}
                  badge={
                    <span
                      className={cn(
                        "inline-flex items-center whitespace-nowrap rounded-full border px-2 py-0.5 text-xs font-medium",
                        coupon.is_active
                          ? "border-green-200 bg-green-50 text-green-900"
                          : "border-red-200 bg-red-50 text-red-900",
                      )}
                    >
                      {coupon.is_active ? "Active" : "Inactive"}
                    </span>
                  }
                />
                <AdminCardRow label="Discount">
                  {coupon.discount_type === "percentage"
                    ? `${coupon.discount_value}% off`
                    : `${formatUsd(coupon.discount_value)} off`}
                </AdminCardRow>
                {coupon.minimum_order_amount !== null && (
                  <AdminCardRow label="Min. order">
                    {formatUsd(coupon.minimum_order_amount)}
                  </AdminCardRow>
                )}
                <AdminCardRow label="Used">
                  {coupon.used_count}
                  {coupon.usage_limit !== null && ` / ${coupon.usage_limit}`}
                </AdminCardRow>
                <AdminCardRow label="Valid until">
                  {coupon.expires_at
                    ? new Date(coupon.expires_at).toLocaleDateString()
                    : "No expiry"}
                </AdminCardRow>
                <AdminCardActions>
                  <button
                    type="button"
                    role="switch"
                    aria-checked={coupon.is_active}
                    aria-label={`${coupon.is_active ? "Deactivate" : "Activate"} coupon ${coupon.code}`}
                    onClick={() => onToggleActive(coupon)}
                    className={cn(
                      "relative h-6 w-11 rounded-full border transition-colors",
                      coupon.is_active
                        ? "border-primary bg-primary"
                        : "border-input bg-muted",
                    )}
                  >
                    <span
                      className={cn(
                        "absolute top-0.5 size-4.5 rounded-full bg-white",
                        coupon.is_active ? "left-[22px]" : "left-0.5",
                      )}
                    />
                  </button>
                  <Button
                    size="sm"
                    variant="outline"
                    onClick={() => {
                      setEditing(coupon);
                      setCreating(false);
                    }}
                  >
                    Edit
                  </Button>
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => onDelete(coupon)}
                  >
                    Delete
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
                  <th className="px-4 py-3 font-medium">Code</th>
                  <th className="px-4 py-3 font-medium">Discount</th>
                  <th className="px-4 py-3 font-medium">Used</th>
                  <th className="px-4 py-3 font-medium">Valid until</th>
                  <th className="px-4 py-3 font-medium">Active</th>
                  <th className="px-4 py-3 font-medium">Actions</th>
                </tr>
              </thead>
              <tbody>
                {coupons.data.items.map((coupon) => (
                  <tr
                    key={coupon.id}
                    className="border-b border-border last:border-0 hover:bg-accent/40"
                  >
                    <td className="px-4 py-3">
                      <span className="font-mono text-[13px] font-medium">
                        {coupon.code}
                      </span>
                      {coupon.description && (
                        <div className="text-xs text-muted-foreground">
                          {coupon.description}
                        </div>
                      )}
                    </td>
                    <td className="px-4 py-3 tabular-nums">
                      {coupon.discount_type === "percentage"
                        ? `${coupon.discount_value}% off`
                        : `${formatUsd(coupon.discount_value)} off`}
                      {coupon.minimum_order_amount !== null && (
                        <div className="text-xs text-muted-foreground">
                          min. order {formatUsd(coupon.minimum_order_amount)}
                        </div>
                      )}
                    </td>
                    <td className="px-4 py-3 tabular-nums">
                      {coupon.used_count}
                      {coupon.usage_limit !== null && ` / ${coupon.usage_limit}`}
                    </td>
                    <td className="px-4 py-3 tabular-nums">
                      {coupon.expires_at
                        ? new Date(coupon.expires_at).toLocaleDateString()
                        : "No expiry"}
                    </td>
                    <td className="px-4 py-3">
                      <button
                        type="button"
                        role="switch"
                        aria-checked={coupon.is_active}
                        aria-label={`${coupon.is_active ? "Deactivate" : "Activate"} coupon ${coupon.code}`}
                        onClick={() => onToggleActive(coupon)}
                        className={cn(
                          "relative h-6 w-11 rounded-full border transition-colors",
                          coupon.is_active
                            ? "border-primary bg-primary"
                            : "border-input bg-muted",
                        )}
                      >
                        <span
                          className={cn(
                            "absolute top-0.5 size-4.5 rounded-full bg-white",
                            coupon.is_active ? "left-[22px]" : "left-0.5",
                          )}
                        />
                      </button>
                    </td>
                    <td className="px-4 py-3">
                      <div className="flex gap-2">
                        <Button
                          size="sm"
                          variant="outline"
                          onClick={() => {
                            setEditing(coupon);
                            setCreating(false);
                          }}
                        >
                          Edit
                        </Button>
                        <Button
                          size="sm"
                          variant="ghost"
                          onClick={() => onDelete(coupon)}
                        >
                          Delete
                        </Button>
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          </div>
          <Pagination meta={coupons.data.pagination} onPage={setPage} />
        </>
      )}
    </div>
  );
}
