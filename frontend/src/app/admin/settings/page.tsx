"use client";

import { useForm, useWatch } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { EmptyState } from "@/components/shared/empty-state";
import { FormSkeleton } from "@/components/skeletons/admin-skeletons";
import { Button } from "@/components/ui/button";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import {
  settingsFormSchema,
  type SettingsFormValues,
} from "@/schemas/settings";
import { adminService } from "@/services/admin.service";
import type { StoreSettings } from "@/types/admin";
import { cn } from "@/lib/utils";

const inputClass =
  "h-10 w-full rounded-md border border-input bg-background px-3 text-sm";
const labelClass = "flex flex-col gap-1 text-sm font-medium";
const errorClass = "text-sm font-normal text-destructive";
const sectionClass = "rounded-xl border border-border bg-card px-5 py-5";

function centsToDollars(cents: number): string {
  return (cents / 100).toFixed(2);
}

function formDefaults(settings: StoreSettings): SettingsFormValues {
  return {
    storeName: settings.storeName,
    supportEmail: settings.supportEmail,
    supportPhone: settings.supportPhone ?? "",
    defaultShippingCost: centsToDollars(settings.shipping.defaultShippingCost),
    freeShippingThreshold: centsToDollars(
      settings.shipping.freeShippingThreshold,
    ),
    taxEnabled: settings.tax.enabled,
    taxRate: String(settings.tax.rate),
  };
}

function toInput(
  values: SettingsFormValues,
  current: StoreSettings,
): StoreSettings {
  const phone = values.supportPhone?.trim() ?? "";
  return {
    storeName: values.storeName.trim(),
    // Fixed for this store — always sent back unchanged.
    currency: current.currency,
    market: current.market,
    supportEmail: values.supportEmail.trim(),
    supportPhone: phone === "" ? null : phone,
    shipping: {
      defaultShippingCost: Math.round(Number(values.defaultShippingCost) * 100),
      freeShippingThreshold: Math.round(
        Number(values.freeShippingThreshold) * 100,
      ),
    },
    tax: {
      enabled: values.taxEnabled,
      rate: Number(values.taxRate),
    },
  };
}

function SettingsForm({ settings }: { settings: StoreSettings }) {
  const queryClient = useQueryClient();
  const form = useForm<SettingsFormValues>({
    resolver: zodResolver(settingsFormSchema),
    defaultValues: formDefaults(settings),
  });
  const taxEnabled = useWatch({ control: form.control, name: "taxEnabled" });
  const errors = form.formState.errors;

  async function onSubmit(values: SettingsFormValues) {
    try {
      const saved = await adminService.updateSettings(
        toInput(values, settings),
      );
      toast.success("Store settings saved");
      queryClient.setQueryData(["admin", "settings"], saved);
    } catch (error) {
      toast.error(adminErrorMessage(error));
    }
  }

  return (
    <form
      onSubmit={form.handleSubmit(onSubmit)}
      className="flex flex-col gap-6"
      aria-label="Store settings"
    >
      <section className={sectionClass} aria-label="Store">
        <h2 className="text-base font-semibold">Store</h2>
        <div className="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2">
          <label className={labelClass}>
            Store name
            <input {...form.register("storeName")} className={inputClass} />
            {errors.storeName && (
              <span className={errorClass}>{errors.storeName.message}</span>
            )}
          </label>
          <label className={labelClass}>
            Support email
            <input
              type="email"
              {...form.register("supportEmail")}
              className={inputClass}
            />
            {errors.supportEmail && (
              <span className={errorClass}>{errors.supportEmail.message}</span>
            )}
          </label>
          <label className={labelClass}>
            Support phone (optional)
            <input
              {...form.register("supportPhone")}
              placeholder="Not set"
              className={inputClass}
            />
            {errors.supportPhone && (
              <span className={errorClass}>{errors.supportPhone.message}</span>
            )}
          </label>
          <div className={labelClass}>
            Currency
            <span className="flex h-10 items-center rounded-md border border-input bg-muted px-3 text-sm text-muted-foreground">
              {settings.currency}
            </span>
            <span className="text-xs font-normal text-muted-foreground">
              Fixed — the store sells in USD only.
            </span>
          </div>
          <div className={labelClass}>
            Market
            <span className="flex h-10 items-center rounded-md border border-input bg-muted px-3 text-sm text-muted-foreground">
              {settings.market}
            </span>
            <span className="text-xs font-normal text-muted-foreground">
              Fixed — the store ships worldwide.
            </span>
          </div>
        </div>
      </section>

      <section className={sectionClass} aria-label="Shipping">
        <h2 className="text-base font-semibold">Shipping</h2>
        <div className="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2">
          <label className={labelClass}>
            Default shipping cost ($)
            <input
              {...form.register("defaultShippingCost")}
              inputMode="decimal"
              step="0.01"
              type="number"
              min="0"
              className={inputClass}
            />
            {errors.defaultShippingCost && (
              <span className={errorClass}>
                {errors.defaultShippingCost.message}
              </span>
            )}
          </label>
          <label className={labelClass}>
            Free-shipping threshold ($)
            <input
              {...form.register("freeShippingThreshold")}
              inputMode="decimal"
              step="0.01"
              type="number"
              min="0"
              className={inputClass}
            />
            <span className="text-xs font-normal text-muted-foreground">
              Orders at or above this amount (after discounts) ship free.
            </span>
            {errors.freeShippingThreshold && (
              <span className={errorClass}>
                {errors.freeShippingThreshold.message}
              </span>
            )}
          </label>
        </div>
      </section>

      <section className={sectionClass} aria-label="Tax">
        <h2 className="text-base font-semibold">Tax</h2>
        <div className="mt-4 grid grid-cols-1 gap-4 sm:grid-cols-2">
          <div className={labelClass}>
            Charge tax
            <span className="flex h-10 items-center gap-2">
              <button
                type="button"
                role="switch"
                aria-checked={taxEnabled}
                aria-label="Toggle tax"
                onClick={() =>
                  form.setValue("taxEnabled", !taxEnabled, {
                    shouldValidate: true,
                  })
                }
                className={cn(
                  "relative h-6 w-11 rounded-full border transition-colors",
                  taxEnabled
                    ? "border-primary bg-primary"
                    : "border-input bg-muted",
                )}
              >
                <span
                  className={cn(
                    "absolute top-0.5 size-4.5 rounded-full bg-white",
                    taxEnabled ? "left-[22px]" : "left-0.5",
                  )}
                />
              </button>
              <span className="text-sm font-normal">
                {taxEnabled ? "Enabled" : "Disabled"}
              </span>
            </span>
          </div>
          <label className={labelClass}>
            Tax rate (%)
            <input
              {...form.register("taxRate")}
              inputMode="decimal"
              step="0.01"
              type="number"
              min="0"
              max="100"
              disabled={!taxEnabled}
              className={inputClass}
            />
            <span className="text-xs font-normal text-muted-foreground">
              Applied to the subtotal after discounts.
            </span>
            {errors.taxRate && (
              <span className={errorClass}>{errors.taxRate.message}</span>
            )}
          </label>
        </div>
      </section>

      <div>
        <Button type="submit" disabled={form.formState.isSubmitting}>
          {form.formState.isSubmitting ? "Saving…" : "Save settings"}
        </Button>
      </div>
    </form>
  );
}

export default function AdminSettingsPage() {
  const settings = useQuery({
    queryKey: ["admin", "settings"],
    queryFn: () => adminService.getSettings(),
  });

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-2xl font-semibold tracking-tight">Settings</h1>

      {settings.isPending ? (
        <FormSkeleton fields={6} />
      ) : settings.isError ? (
        <EmptyState
          title="Could not load settings"
          description={adminErrorMessage(settings.error)}
        />
      ) : (
        <SettingsForm settings={settings.data} />
      )}
    </div>
  );
}
