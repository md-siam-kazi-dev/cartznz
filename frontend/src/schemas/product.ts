import { z } from "zod";

/** Admin product form schema — mirrors the backend validation rules
 *  (DATABASE.md section 7): prices are entered in dollars in the form
 *  and converted to integer cents on submit. */

const imageUrl = z
  .string()
  .trim()
  .min(1, "Image URL is required")
  .refine((v) => v.startsWith("https://"), "Image URL must use https")
  .refine((v) => {
    const path = v.split(/[?#]/)[0];
    return /\.(jpg|jpeg|png|webp|avif|gif)$/i.test(path);
  }, "Image URL must end in jpg, jpeg, png, webp, avif or gif");

export const variantFormSchema = z
  .object({
    id: z.string().optional(),
    sku: z.string().trim().min(1, "Variant SKU is required"),
    name: z.string().trim().min(1, "Variant name is required"),
    priceDollars: z.number().min(0, "Price cannot be negative"),
    compareDollars: z.number().nullable(),
    quantity: z.number().int().min(0, "Stock cannot be negative"),
    lowStockThreshold: z.number().int().min(0),
    isActive: z.boolean(),
    attributesText: z.string(),
  })
  .refine(
    (v) => v.compareDollars === null || v.compareDollars > v.priceDollars,
    {
      message: "Compare-at price must be greater than the price",
      path: ["compareDollars"],
    },
  );

export const productFormSchema = z
  .object({
    name: z.string().trim().min(1, "Name is required").max(200),
    slug: z.string().trim().max(220),
    sku: z.string().trim().min(1, "SKU is required"),
    categoryId: z.string().min(1, "Category is required"),
    description: z.string(),
    shortDescription: z.string().max(500),
    priceDollars: z.number().min(0, "Price cannot be negative"),
    compareDollars: z.number().nullable(),
    status: z.enum(["draft", "active", "archived"]),
    isFeatured: z.boolean(),
    quantity: z.number().int().min(0, "Stock cannot be negative"),
    reserved: z.number().int().min(0, "Reserved cannot be negative"),
    trackInventory: z.boolean(),
    lowStockThreshold: z.number().int().min(0),
    tagsText: z.string(),
    attributesText: z.string(),
    seoTitle: z.string().max(200),
    seoDescription: z.string().max(500),
    seoKeywords: z.string(),
    images: z.array(
      z.object({
        url: imageUrl,
        alt: z.string(),
        isPrimary: z.boolean(),
      }),
    ),
    variants: z.array(variantFormSchema),
  })
  .refine(
    (v) => v.compareDollars === null || v.compareDollars > v.priceDollars,
    {
      message: "Compare-at price must be greater than the price",
      path: ["compareDollars"],
    },
  )
  .refine((v) => v.status !== "active" || v.images.length >= 1, {
    message: "An active product needs at least one image",
    path: ["images"],
  });

export type ProductFormValues = z.infer<typeof productFormSchema>;
export type VariantFormValues = z.infer<typeof variantFormSchema>;

/** Parse "key=value" lines (product/variant attributes) into a record. */
export function parseAttributes(text: string): Record<string, string> {
  const out: Record<string, string> = {};
  for (const line of text.split("\n")) {
    const idx = line.indexOf("=");
    if (idx <= 0) continue;
    const key = line.slice(0, idx).trim();
    const value = line.slice(idx + 1).trim();
    if (key) out[key] = value;
  }
  return out;
}

export function attributesToText(attrs: Record<string, string>): string {
  return Object.entries(attrs)
    .map(([k, v]) => `${k}=${v}`)
    .join("\n");
}

export function parseTags(text: string): string[] {
  return text
    .split(",")
    .map((t) => t.trim())
    .filter(Boolean);
}
