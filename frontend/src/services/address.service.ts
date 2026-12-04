import { apiClient } from "@/services/api-client";
import type { Address, AddressInput } from "@/types/shop";

/** Address book endpoints — Phase 4. Strictly the caller's own
 *  addresses; the backend returns 404 for anyone else's. */
export const addressService = {
  list: () => apiClient.get<Address[]>("/addresses"),
  create: (input: AddressInput) => apiClient.post<Address>("/addresses", input),
  update: (id: string, input: AddressInput) =>
    apiClient.patch<Address>(`/addresses/${id}`, input),
  remove: (id: string) => apiClient.delete<{ deleted: boolean }>(`/addresses/${id}`),
};
