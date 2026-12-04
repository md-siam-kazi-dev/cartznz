"use client";

import { useQuery } from "@tanstack/react-query";

import { productService } from "@/services/product.service";
import type { ProductListParams } from "@/types/product";

export function useProducts(params: ProductListParams = {}) {
  return useQuery({
    queryKey: ["products", params],
    queryFn: () => productService.list(params),
  });
}

export function useProduct(slug: string) {
  return useQuery({
    queryKey: ["products", slug],
    queryFn: () => productService.bySlug(slug),
    enabled: slug.length > 0,
  });
}
