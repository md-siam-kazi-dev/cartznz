import { ProductForm } from "@/features/admin/components/product-form";

export default function NewProductPage() {
  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-2xl font-semibold tracking-tight">Add product</h1>
      <ProductForm />
    </div>
  );
}
