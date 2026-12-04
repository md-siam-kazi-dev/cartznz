"use client";

import { useState, type FormEvent } from "react";

import { Button } from "@/components/ui/button";
import type { Address, AddressInput } from "@/types/shop";

const EMPTY: AddressInput = {
  full_name: "",
  phone: "",
  address_line1: "",
  address_line2: "",
  city: "",
  state: "",
  postal_code: "",
  country: "",
  label: "Home",
  is_default: false,
};

export function addressToInput(address: Address): AddressInput {
  return {
    full_name: address.full_name,
    phone: address.phone,
    address_line1: address.address_line1,
    address_line2: address.address_line2 ?? "",
    city: address.city,
    state: address.state,
    postal_code: address.postal_code,
    country: address.country,
    label: address.label,
    is_default: address.is_default,
  };
}

/** Plain controlled address form (international fields), shared by the
 *  account address book and the checkout "add new address" flow. */
export function AddressForm({
  initial,
  submitLabel,
  busy,
  onSubmit,
  onCancel,
}: {
  initial?: AddressInput;
  submitLabel: string;
  busy?: boolean;
  onSubmit: (input: AddressInput) => void | Promise<void>;
  onCancel?: () => void;
}) {
  const [form, setForm] = useState<AddressInput>(initial ?? EMPTY);
  const [error, setError] = useState<string | null>(null);

  function set<K extends keyof AddressInput>(key: K, value: AddressInput[K]) {
    setForm((f) => ({ ...f, [key]: value }));
  }

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    const required: (keyof AddressInput)[] = [
      "full_name",
      "phone",
      "address_line1",
      "city",
      "state",
      "postal_code",
      "country",
    ];
    for (const key of required) {
      if (!String(form[key] ?? "").trim()) {
        setError("Please fill in every required field");
        return;
      }
    }
    setError(null);
    await onSubmit({
      ...form,
      address_line2: form.address_line2?.trim() ? form.address_line2 : null,
    });
  }

  const field =
    "h-10 w-full rounded-md border border-input bg-background px-3 text-sm";
  const labelCls = "flex flex-col gap-1 text-sm font-medium";

  return (
    <form onSubmit={handleSubmit} className="flex flex-col gap-3">
      <div className="grid gap-3 sm:grid-cols-2">
        <label className={labelCls}>
          Full name *
          <input
            className={field}
            value={form.full_name}
            onChange={(e) => set("full_name", e.target.value)}
            autoComplete="name"
          />
        </label>
        <label className={labelCls}>
          Phone *
          <input
            className={field}
            value={form.phone}
            onChange={(e) => set("phone", e.target.value)}
            autoComplete="tel"
            placeholder="+14155552671"
          />
        </label>
      </div>
      <label className={labelCls}>
        Address line 1 *
        <input
          className={field}
          value={form.address_line1}
          onChange={(e) => set("address_line1", e.target.value)}
          autoComplete="address-line1"
        />
      </label>
      <label className={labelCls}>
        Address line 2
        <input
          className={field}
          value={form.address_line2 ?? ""}
          onChange={(e) => set("address_line2", e.target.value)}
          autoComplete="address-line2"
        />
      </label>
      <div className="grid gap-3 sm:grid-cols-2">
        <label className={labelCls}>
          City *
          <input
            className={field}
            value={form.city}
            onChange={(e) => set("city", e.target.value)}
            autoComplete="address-level2"
          />
        </label>
        <label className={labelCls}>
          State / Province / Region *
          <input
            className={field}
            value={form.state}
            onChange={(e) => set("state", e.target.value)}
            autoComplete="address-level1"
          />
        </label>
        <label className={labelCls}>
          Postal code *
          <input
            className={field}
            value={form.postal_code}
            onChange={(e) => set("postal_code", e.target.value)}
            autoComplete="postal-code"
          />
        </label>
        <label className={labelCls}>
          Country *
          <input
            className={field}
            value={form.country}
            onChange={(e) => set("country", e.target.value)}
            autoComplete="country-name"
          />
        </label>
      </div>
      <div className="flex flex-wrap items-center gap-4">
        <label className={labelCls}>
          Label
          <input
            className={field}
            value={form.label ?? ""}
            onChange={(e) => set("label", e.target.value)}
            placeholder="Home, Work…"
          />
        </label>
        <label className="flex items-center gap-2 pt-5 text-sm">
          <input
            type="checkbox"
            checked={!!form.is_default}
            onChange={(e) => set("is_default", e.target.checked)}
            className="h-4 w-4"
          />
          Use as my default address
        </label>
      </div>
      {error && <p className="text-sm font-medium text-destructive">{error}</p>}
      <div className="flex gap-2">
        <Button type="submit" disabled={busy}>
          {submitLabel}
        </Button>
        {onCancel && (
          <Button type="button" variant="outline" onClick={onCancel}>
            Cancel
          </Button>
        )}
      </div>
    </form>
  );
}
