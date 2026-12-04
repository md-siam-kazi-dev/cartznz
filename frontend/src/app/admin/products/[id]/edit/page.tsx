"use client";

import { Suspense, use } from "react";
import { useQuery } from "@tanstack/react-query";

import { EmptyState } from "@/components/shared/empty-state";
import { FormSkeleton } from "@/components/skeletons/admin-skeletons";
import { ProductForm } from "@/features/admin/components/product-form";
import { adminErrorMessage } from "@/features/admin/components/admin-error";
import { productService } from "@/services/product.service";

export default function EditProductPage({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-2xl font-semibold tracking-tight">Edit product</h1>
      <Suspense
        fallback={<FormSkeleton fields={8} className="max-w-3xl" />}
      >
        <EditProductContent params={params} />
      </Suspense>
    </div>
  );
}

function EditProductContent({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = use(params);
  const product = useQuery({
    queryKey: ["admin", "products", id],
    queryFn: () => productService.adminGet(id),
  });

  if (product.isPending) {
    return <FormSkeleton fields={8} className="max-w-3xl" />;
  }
  if (product.isError) {
    return (
      <EmptyState
        title="Could not load this product"
        description={adminErrorMessage(product.error)}
      />
    );
  }
  return <ProductForm key={product.data.id} product={product.data} />;
}
