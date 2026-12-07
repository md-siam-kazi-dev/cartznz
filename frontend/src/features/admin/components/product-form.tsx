"use client";

import { useRef, useState, type ChangeEvent } from "react";
import { useRouter } from "next/navigation";
import { useFieldArray, useForm, useWatch } from "react-hook-form";
import { zodResolver } from "@hookform/resolvers/zod";
import { useQuery } from "@tanstack/react-query";
import { Plus, Trash2, Upload } from "lucide-react";
import { toast } from "sonner";

import { Button } from "@/components/ui/button";
import {
  attributesToText,
  parseAttributes,
  parseTags,
  productFormSchema,
  type ProductFormValues,
} from "@/schemas/product";
import { ApiError } from "@/lib/api-error";
import { categoryService } from "@/services/category.service";
import { productService } from "@/services/product.service";
import type {
  CreateProductInput,
  Product,
  UpdateProductInput,
} from "@/types/product";

const inputClass =
  "h-10 w-full rounded-md border border-input bg-background px-3 text-sm";
const labelClass = "flex flex-col gap-1 text-sm font-medium";
const errorClass = "text-sm font-normal text-destructive";

/** Backend upload cap for product images (decoded bytes). */
const MAX_IMAGE_BYTES = 10 * 1024 * 1024;

function readFileAsDataUrl(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result));
    reader.onerror = () =>
      reject(reader.error ?? new Error("could not read the selected file"));
    reader.readAsDataURL(file);
  });
}

function dollars(cents: number): number {
  return Math.round(cents) / 100;
}

function toCents(d: number): number {
  return Math.round(d * 100);
}

function defaultsFrom(product?: Product): ProductFormValues {
  if (!product) {
    return {
      name: "",
      slug: "",
      sku: "",
      categoryId: "",
      description: "",
      shortDescription: "",
      priceDollars: 0,
      compareDollars: null,
      status: "draft",
      isFeatured: false,
      quantity: 0,
      reserved: 0,
      trackInventory: true,
      lowStockThreshold: 5,
      tagsText: "",
      attributesText: "",
      seoTitle: "",
      seoDescription: "",
      seoKeywords: "",
      images: [],
      variants: [],
    };
  }
  return {
    name: product.name,
    slug: product.slug,
    sku: product.sku,
    categoryId: product.category_id,
    description: product.description,
    shortDescription: product.short_description,
    priceDollars: dollars(product.price),
    compareDollars:
      product.compare_at_price != null ? dollars(product.compare_at_price) : null,
    status: product.status,
    isFeatured: product.is_featured,
    quantity: product.inventory.quantity,
    reserved: product.inventory.reserved,
    trackInventory: product.inventory.track_inventory,
    lowStockThreshold: product.inventory.low_stock_threshold,
    tagsText: product.tags.join(", "),
    attributesText: attributesToText(product.attributes),
    seoTitle: product.seo.title,
    seoDescription: product.seo.description,
    seoKeywords: product.seo.keywords.join(", "),
    images: product.images.map((i) => ({
      url: i.url,
      alt: i.alt,
      isPrimary: i.is_primary,
    })),
    variants: product.variants.map((v) => ({
      id: v.id,
      sku: v.sku,
      name: v.name,
      priceDollars: dollars(v.price),
      compareDollars:
        v.compare_at_price != null ? dollars(v.compare_at_price) : null,
      quantity: v.inventory.quantity,
      lowStockThreshold: v.inventory.low_stock_threshold,
      isActive: v.is_active,
      attributesText: attributesToText(v.attributes),
    })),
  };
}

export function ProductForm({ product }: { product?: Product }) {
  const router = useRouter();
  const editing = Boolean(product);
  const { data: categories } = useQuery({
    queryKey: ["admin", "categories"],
    queryFn: () => categoryService.adminList(),
  });

  const form = useForm<ProductFormValues>({
    resolver: zodResolver(productFormSchema),
    defaultValues: defaultsFrom(product),
  });
  const {
    register,
    handleSubmit,
    control,
    formState: { errors, isSubmitting },
  } = form;

  const images = useFieldArray({ control, name: "images" });
  const variants = useFieldArray({ control, name: "variants" });
  const watchedImages = useWatch({ control, name: "images" });

  const fileInputRef = useRef<HTMLInputElement>(null);
  const [uploading, setUploading] = useState(false);

  async function onPickImageFile(event: ChangeEvent<HTMLInputElement>) {
    const file = event.target.files?.[0];
    // Reset the input so picking the same file again re-fires change.
    event.target.value = "";
    if (!file) return;
    if (file.size > MAX_IMAGE_BYTES) {
      toast.error("Image is too large — uploads are limited to 10 MB");
      return;
    }
    setUploading(true);
    try {
      const dataUrl = await readFileAsDataUrl(file);
      const uploaded = await productService.uploadImage({
        filename: file.name,
        data_base64: dataUrl,
      });
      images.append({
        url: uploaded.url,
        alt: "",
        isPrimary: images.fields.length === 0,
      });
      toast.success("Image uploaded");
    } catch (error) {
      toast.error(
        error instanceof ApiError &&
          error.code === "IMAGE_STORAGE_NOT_CONFIGURED"
          ? "Image uploads are not configured — paste an image URL instead"
          : error instanceof ApiError
            ? error.message
            : "Image upload failed",
      );
    } finally {
      setUploading(false);
    }
  }

  async function onSubmit(values: ProductFormValues) {
    const payload: CreateProductInput = {
      name: values.name,
      slug: values.slug.trim() === "" ? undefined : values.slug.trim(),
      description: values.description,
      short_description: values.shortDescription,
      category_id: values.categoryId,
      sku: values.sku,
      images: values.images.map((img, i) => ({
        url: img.url,
        alt: img.alt,
        is_primary: img.isPrimary,
        sort_order: i,
      })),
      price: toCents(values.priceDollars),
      compare_at_price:
        values.compareDollars != null ? toCents(values.compareDollars) : null,
      variants: values.variants.map((v) => ({
        id: v.id,
        sku: v.sku,
        name: v.name,
        attributes: parseAttributes(v.attributesText),
        price: toCents(v.priceDollars),
        compare_at_price:
          v.compareDollars != null ? toCents(v.compareDollars) : null,
        inventory: {
          quantity: v.quantity,
          reserved: 0,
          track_inventory: true,
          low_stock_threshold: v.lowStockThreshold,
        },
        is_active: v.isActive,
      })),
      inventory: {
        quantity: values.quantity,
        reserved: values.reserved,
        track_inventory: values.trackInventory,
        low_stock_threshold: values.lowStockThreshold,
      },
      attributes: parseAttributes(values.attributesText),
      tags: parseTags(values.tagsText),
      status: values.status,
      is_featured: values.isFeatured,
      seo: {
        title: values.seoTitle,
        description: values.seoDescription,
        keywords: parseTags(values.seoKeywords),
      },
    };

    try {
      if (product) {
        const update: UpdateProductInput = { ...payload };
        // Preserve variant reserved stock on edit: the form only edits
        // quantities, so re-attach each variant's stored reserved value.
        update.variants = payload.variants.map((v) => {
          const original = product.variants.find((o) => o.id === v.id);
          return original
            ? {
                ...v,
                inventory: {
                  ...v.inventory,
                  reserved: original.inventory.reserved,
                  track_inventory: original.inventory.track_inventory,
                },
              }
            : v;
        });
        if (payload.compare_at_price === null && product.compare_at_price !== null) {
          update.clear_compare_at_price = true;
        }
        await productService.adminUpdate(product.id, update);
        toast.success("Product updated");
      } else {
        await productService.adminCreate(payload);
        toast.success("Product created");
      }
      router.push("/admin/products");
      router.refresh();
    } catch (error) {
      toast.error(
        error instanceof ApiError
          ? error.status === 403
            ? "Admin access required — you are not signed in as an admin."
            : error.message
          : "Could not save the product",
      );
    }
  }

  return (
    <form
      onSubmit={handleSubmit(onSubmit)}
      className="flex max-w-3xl flex-col gap-6"
      noValidate
    >
      <fieldset className="flex flex-col gap-4 rounded-xl border border-border p-4">
        <legend className="px-1 text-sm font-semibold">Basic information</legend>
        <label className={labelClass}>
          Name
          <input className={inputClass} {...register("name")} />
          {errors.name && <span className={errorClass}>{errors.name.message}</span>}
        </label>
        <div className="grid gap-4 sm:grid-cols-2">
          <label className={labelClass}>
            Slug <span className="font-normal text-muted-foreground">(optional, auto-generated)</span>
            <input className={inputClass} {...register("slug")} />
          </label>
          <label className={labelClass}>
            SKU
            <input className={inputClass} {...register("sku")} />
            {errors.sku && <span className={errorClass}>{errors.sku.message}</span>}
          </label>
        </div>
        <label className={labelClass}>
          Category
          <select className={inputClass} {...register("categoryId")}>
            <option value="">Select a category…</option>
            {(categories ?? []).map((c) => (
              <option key={c.id} value={c.id}>
                {c.parent_id ? `— ${c.name}` : c.name}
              </option>
            ))}
          </select>
          {errors.categoryId && (
            <span className={errorClass}>{errors.categoryId.message}</span>
          )}
        </label>
        <label className={labelClass}>
          Short description
          <input className={inputClass} {...register("shortDescription")} />
        </label>
        <label className={labelClass}>
          Description
          <textarea
            rows={5}
            className="rounded-md border border-input bg-background px-3 py-2 text-sm"
            {...register("description")}
          />
        </label>
      </fieldset>

      <fieldset className="flex flex-col gap-4 rounded-xl border border-border p-4">
        <legend className="px-1 text-sm font-semibold">Media</legend>
        {images.fields.map((field, i) => (
          <div key={field.id} className="flex flex-wrap items-end gap-2">
            {watchedImages?.[i]?.url ? (
              // Arbitrary remote URLs (ImgBB, CJ, pasted) — next/image
              // would need every host allow-listed, so a plain img is
              // used for this admin-only thumbnail.
              // eslint-disable-next-line @next/next/no-img-element
              <img
                src={watchedImages[i].url}
                alt=""
                className="h-10 w-10 shrink-0 rounded-md border border-border object-cover"
              />
            ) : null}
            <label className="min-w-52 flex-1 flex-col gap-1 text-sm font-medium">
              URL (https)
              <input
                className={inputClass}
                placeholder="https://…/product.webp"
                {...register(`images.${i}.url`)}
              />
              {errors.images?.[i]?.url && (
                <span className={errorClass}>{errors.images[i]?.url?.message}</span>
              )}
            </label>
            <label className="flex w-40 flex-col gap-1 text-sm font-medium">
              Alt text
              <input className={inputClass} {...register(`images.${i}.alt`)} />
            </label>
            <label className="flex items-center gap-2 pb-2 text-sm">
              <input type="checkbox" {...register(`images.${i}.isPrimary`)} />
              Primary
            </label>
            <Button
              type="button"
              variant="outline"
              size="icon"
              onClick={() => images.remove(i)}
              aria-label="Remove image"
            >
              <Trash2 />
            </Button>
          </div>
        ))}
        <div className="flex flex-wrap items-center gap-2">
          <input
            ref={fileInputRef}
            type="file"
            accept="image/jpeg,image/png,image/webp,image/gif"
            className="hidden"
            onChange={onPickImageFile}
          />
          <Button
            type="button"
            size="sm"
            disabled={uploading}
            onClick={() => fileInputRef.current?.click()}
          >
            <Upload /> {uploading ? "Uploading…" : "Upload image"}
          </Button>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={() => images.append({ url: "", alt: "", isPrimary: images.fields.length === 0 })}
          >
            <Plus /> Add image URL
          </Button>
          <span className="text-xs font-normal text-muted-foreground">
            JPEG, PNG, WebP or GIF up to 10 MB — or paste a URL instead.
          </span>
        </div>
        {errors.images?.root && (
          <span className={errorClass}>{errors.images.root.message}</span>
        )}
        {typeof errors.images?.message === "string" && (
          <span className={errorClass}>{errors.images.message}</span>
        )}
      </fieldset>

      <fieldset className="flex flex-col gap-4 rounded-xl border border-border p-4">
        <legend className="px-1 text-sm font-semibold">Pricing (USD)</legend>
        <div className="grid gap-4 sm:grid-cols-2">
          <label className={labelClass}>
            Price ($)
            <input
              type="number"
              step="0.01"
              min="0"
              className={inputClass}
              {...register("priceDollars", { valueAsNumber: true })}
            />
            {errors.priceDollars && (
              <span className={errorClass}>{errors.priceDollars.message}</span>
            )}
          </label>
          <label className={labelClass}>
            Compare-at price ($) <span className="font-normal text-muted-foreground">(optional)</span>
            <input
              type="number"
              step="0.01"
              min="0"
              className={inputClass}
              {...register("compareDollars", {
                setValueAs: (v) => (v === "" || v === null ? null : Number(v)),
              })}
            />
            {errors.compareDollars && (
              <span className={errorClass}>{errors.compareDollars.message}</span>
            )}
          </label>
        </div>
      </fieldset>

      <fieldset className="flex flex-col gap-4 rounded-xl border border-border p-4">
        <legend className="px-1 text-sm font-semibold">
          Inventory {variants.fields.length > 0 && "(per variant below)"}
        </legend>
        <div className="grid gap-4 sm:grid-cols-3">
          <label className={labelClass}>
            Stock quantity
            <input
              type="number"
              min="0"
              className={inputClass}
              {...register("quantity", { valueAsNumber: true })}
            />
            {errors.quantity && (
              <span className={errorClass}>{errors.quantity.message}</span>
            )}
          </label>
          <label className={labelClass}>
            Reserved
            <input
              type="number"
              min="0"
              className={inputClass}
              {...register("reserved", { valueAsNumber: true })}
            />
          </label>
          <label className={labelClass}>
            Low-stock threshold
            <input
              type="number"
              min="0"
              className={inputClass}
              {...register("lowStockThreshold", { valueAsNumber: true })}
            />
          </label>
        </div>
        <label className="flex items-center gap-2 text-sm">
          <input type="checkbox" {...register("trackInventory")} />
          Track inventory for this product
        </label>
      </fieldset>

      <fieldset className="flex flex-col gap-4 rounded-xl border border-border p-4">
        <legend className="px-1 text-sm font-semibold">Variants</legend>
        {variants.fields.map((field, i) => (
          <div
            key={field.id}
            className="flex flex-col gap-3 rounded-lg border border-border p-3"
          >
            <div className="grid gap-3 sm:grid-cols-2">
              <label className={labelClass}>
                Variant name
                <input
                  className={inputClass}
                  placeholder="e.g. Black / M"
                  {...register(`variants.${i}.name`)}
                />
                {errors.variants?.[i]?.name && (
                  <span className={errorClass}>{errors.variants[i]?.name?.message}</span>
                )}
              </label>
              <label className={labelClass}>
                Variant SKU
                <input className={inputClass} {...register(`variants.${i}.sku`)} />
                {errors.variants?.[i]?.sku && (
                  <span className={errorClass}>{errors.variants[i]?.sku?.message}</span>
                )}
              </label>
              <label className={labelClass}>
                Price ($)
                <input
                  type="number"
                  step="0.01"
                  min="0"
                  className={inputClass}
                  {...register(`variants.${i}.priceDollars`, { valueAsNumber: true })}
                />
              </label>
              <label className={labelClass}>
                Compare-at ($)
                <input
                  type="number"
                  step="0.01"
                  min="0"
                  className={inputClass}
                  {...register(`variants.${i}.compareDollars`, {
                    setValueAs: (v) => (v === "" || v === null ? null : Number(v)),
                  })}
                />
                {errors.variants?.[i]?.compareDollars && (
                  <span className={errorClass}>
                    {errors.variants[i]?.compareDollars?.message}
                  </span>
                )}
              </label>
              <label className={labelClass}>
                Stock
                <input
                  type="number"
                  min="0"
                  className={inputClass}
                  {...register(`variants.${i}.quantity`, { valueAsNumber: true })}
                />
              </label>
              <label className={labelClass}>
                Low-stock threshold
                <input
                  type="number"
                  min="0"
                  className={inputClass}
                  {...register(`variants.${i}.lowStockThreshold`, { valueAsNumber: true })}
                />
              </label>
            </div>
            <label className={labelClass}>
              Attributes <span className="font-normal text-muted-foreground">(one key=value per line)</span>
              <textarea
                rows={2}
                className="rounded-md border border-input bg-background px-3 py-2 text-sm"
                placeholder={"color=Black\nsize=M"}
                {...register(`variants.${i}.attributesText`)}
              />
            </label>
            <div className="flex items-center justify-between">
              <label className="flex items-center gap-2 text-sm">
                <input type="checkbox" {...register(`variants.${i}.isActive`)} />
                Active
              </label>
              <Button
                type="button"
                variant="outline"
                size="sm"
                onClick={() => variants.remove(i)}
              >
                <Trash2 /> Remove variant
              </Button>
            </div>
          </div>
        ))}
        <div>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={() =>
              variants.append({
                sku: "",
                name: "",
                priceDollars: 0,
                compareDollars: null,
                quantity: 0,
                lowStockThreshold: 3,
                isActive: true,
                attributesText: "",
              })
            }
          >
            <Plus /> Add variant
          </Button>
        </div>
      </fieldset>

      <fieldset className="flex flex-col gap-4 rounded-xl border border-border p-4">
        <legend className="px-1 text-sm font-semibold">Publishing, attributes & SEO</legend>
        <div className="grid gap-4 sm:grid-cols-2">
          <label className={labelClass}>
            Status
            <select className={inputClass} {...register("status")}>
              <option value="draft">Draft</option>
              <option value="active">Active (published)</option>
              <option value="archived">Archived</option>
            </select>
          </label>
          <label className="flex items-center gap-2 self-end pb-2 text-sm">
            <input type="checkbox" {...register("isFeatured")} />
            Featured product
            <span className="font-normal text-muted-foreground">
              (homepage section, max 8)
            </span>
          </label>
        </div>
        <label className={labelClass}>
          Tags <span className="font-normal text-muted-foreground">(comma separated)</span>
          <input className={inputClass} {...register("tagsText")} />
        </label>
        <label className={labelClass}>
          Attributes / specifications{" "}
          <span className="font-normal text-muted-foreground">(one key=value per line)</span>
          <textarea
            rows={3}
            className="rounded-md border border-input bg-background px-3 py-2 text-sm"
            placeholder={"brand=Example\nmaterial=Cotton"}
            {...register("attributesText")}
          />
        </label>
        <label className={labelClass}>
          SEO title
          <input className={inputClass} {...register("seoTitle")} />
        </label>
        <label className={labelClass}>
          SEO description
          <textarea
            rows={2}
            className="rounded-md border border-input bg-background px-3 py-2 text-sm"
            {...register("seoDescription")}
          />
        </label>
        <label className={labelClass}>
          SEO keywords <span className="font-normal text-muted-foreground">(comma separated)</span>
          <input className={inputClass} {...register("seoKeywords")} />
        </label>
      </fieldset>

      <div className="flex gap-3">
        <Button type="submit" disabled={isSubmitting}>
          {isSubmitting
            ? "Saving…"
            : editing
              ? "Save changes"
              : "Create product"}
        </Button>
        <Button
          type="button"
          variant="outline"
          onClick={() => router.push("/admin/products")}
        >
          Cancel
        </Button>
      </div>
    </form>
  );
}
