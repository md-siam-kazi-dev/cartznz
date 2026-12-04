"use client";

import { useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Pencil, Plus, Trash2 } from "lucide-react";
import { toast } from "sonner";

import { EmptyState } from "@/components/shared/empty-state";
import { AddressGridSkeleton } from "@/components/skeletons/commerce-skeletons";
import { Button } from "@/components/ui/button";
import {
  AddressForm,
  addressToInput,
} from "@/features/account/components/address-form";
import { ApiError } from "@/lib/api-error";
import { addressService } from "@/services/address.service";
import type { Address, AddressInput } from "@/types/shop";

export default function AccountAddressesPage() {
  const queryClient = useQueryClient();
  const [editing, setEditing] = useState<Address | "new" | null>(null);
  const [busy, setBusy] = useState(false);

  const query = useQuery({
    queryKey: ["addresses"],
    queryFn: () => addressService.list(),
    retry: false,
  });
  const addresses = query.data ?? [];

  function refresh() {
    queryClient.invalidateQueries({ queryKey: ["addresses"] });
  }

  function reportError(err: unknown) {
    toast.error(err instanceof ApiError ? err.message : "Something went wrong");
  }

  async function handleSubmit(input: AddressInput) {
    setBusy(true);
    try {
      if (editing === "new") {
        await addressService.create(input);
        toast.success("Address added");
      } else if (editing) {
        await addressService.update(editing.id, input);
        toast.success("Address updated");
      }
      setEditing(null);
      refresh();
    } catch (err) {
      reportError(err);
    } finally {
      setBusy(false);
    }
  }

  async function handleDelete(address: Address) {
    if (!window.confirm(`Delete the "${address.label}" address?`)) return;
    try {
      await addressService.remove(address.id);
      toast.success("Address deleted");
      refresh();
    } catch (err) {
      reportError(err);
    }
  }

  async function handleSetDefault(address: Address) {
    try {
      await addressService.update(address.id, {
        ...addressToInput(address),
        is_default: true,
      });
      toast.success("Default address updated");
      refresh();
    } catch (err) {
      reportError(err);
    }
  }

  return (
    <div className="flex flex-col gap-5">
      <div className="flex items-center justify-between">
        <h2 className="text-2xl font-semibold tracking-tight">Addresses</h2>
        {editing === null && (
          <Button onClick={() => setEditing("new")}>
            <Plus /> Add address
          </Button>
        )}
      </div>

      {editing !== null && (
        <div className="rounded-xl border border-border p-5">
          <h3 className="mb-4 font-semibold">
            {editing === "new" ? "New address" : `Edit ${editing.label} address`}
          </h3>
          <AddressForm
            initial={editing === "new" ? undefined : addressToInput(editing)}
            submitLabel={editing === "new" ? "Add address" : "Save changes"}
            busy={busy}
            onSubmit={handleSubmit}
            onCancel={() => setEditing(null)}
          />
        </div>
      )}

      {query.isLoading ? (
        <AddressGridSkeleton />
      ) : addresses.length === 0 && editing === null ? (
        <EmptyState
          title="No addresses yet"
          description="Add a delivery address to check out faster."
          action={<Button onClick={() => setEditing("new")}>Add your first address</Button>}
        />
      ) : (
        <div className="grid gap-4 sm:grid-cols-2">
          {addresses.map((address) => (
            <article
              key={address.id}
              className="flex flex-col gap-2 rounded-xl border border-border p-4"
            >
              <div className="flex items-center justify-between">
                <span className="font-semibold">{address.label}</span>
                {address.is_default && (
                  <span className="rounded-full bg-primary px-2 py-0.5 text-xs font-semibold text-primary-foreground">
                    Default
                  </span>
                )}
              </div>
              <p className="text-sm leading-relaxed text-muted-foreground">
                {address.full_name}
                <br />
                {address.address_line1}
                {address.address_line2 && (
                  <>
                    <br />
                    {address.address_line2}
                  </>
                )}
                <br />
                {address.city}, {address.state} {address.postal_code}
                <br />
                {address.country}
                <br />
                {address.phone}
              </p>
              <div className="mt-auto flex flex-wrap gap-2 pt-2">
                <Button
                  size="sm"
                  variant="outline"
                  onClick={() => setEditing(address)}
                >
                  <Pencil /> Edit
                </Button>
                {!address.is_default && (
                  <Button
                    size="sm"
                    variant="outline"
                    onClick={() => void handleSetDefault(address)}
                  >
                    Set as default
                  </Button>
                )}
                <Button
                  size="sm"
                  variant="ghost"
                  className="text-destructive"
                  onClick={() => void handleDelete(address)}
                >
                  <Trash2 /> Delete
                </Button>
              </div>
            </article>
          ))}
        </div>
      )}
    </div>
  );
}
