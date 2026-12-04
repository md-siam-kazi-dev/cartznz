"use server";

/** Address book Server Actions (strictly the caller's own addresses). */
import { backend, runAction } from "@/server/backend";
import type { Address, AddressInput } from "@/types/shop";

export async function listAddressesAction() {
  return runAction(() => backend.get<Address[]>("/addresses"));
}

export async function createAddressAction(input: AddressInput) {
  return runAction(() => backend.post<Address>("/addresses", input));
}

export async function updateAddressAction(id: string, input: AddressInput) {
  return runAction(() => backend.patch<Address>(`/addresses/${id}`, input));
}

export async function removeAddressAction(id: string) {
  return runAction(() =>
    backend.delete<{ deleted: boolean }>(`/addresses/${id}`),
  );
}
