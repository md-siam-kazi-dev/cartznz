import { z } from "zod";

/**
 * Store settings form schema — mirrors the backend validation in
 * `settings/dto.rs` (DATABASE.md section 18). Money fields are
 * entered in dollars in the form and converted to integer cents on
 * submit; currency is fixed to USD and market to Global, so they are
 * not form fields at all.
 */
export const settingsFormSchema = z
  .object({
    storeName: z
      .string()
      .trim()
      .min(2, "Store name must be 2–100 characters")
      .max(100, "Store name must be 2–100 characters"),
    supportEmail: z.string().trim().email("A valid support email is required"),
    supportPhone: z
      .string()
      .trim()
      .max(30, "Support phone must be at most 30 characters")
      .optional(),
    defaultShippingCost: z.string().trim().min(1, "Shipping cost is required"),
    freeShippingThreshold: z
      .string()
      .trim()
      .min(1, "Free-shipping threshold is required"),
    taxEnabled: z.boolean(),
    taxRate: z.string().trim().min(1, "Tax rate is required"),
  })
  .superRefine((values, ctx) => {
    // Dollar amounts must be finite, non-negative, and within the
    // backend's 0–10,000,000 cent range.
    const moneyFields = [
      ["defaultShippingCost", "Default shipping cost"],
      ["freeShippingThreshold", "Free-shipping threshold"],
    ] as const;
    for (const [field, label] of moneyFields) {
      const dollars = Number(values[field]);
      if (!Number.isFinite(dollars) || dollars < 0 || dollars > 100_000) {
        ctx.addIssue({
          code: "custom",
          path: [field],
          message: `${label} must be between $0.00 and $100,000.00`,
        });
      }
    }

    const rate = Number(values.taxRate);
    if (!Number.isFinite(rate) || rate < 0 || rate > 100) {
      ctx.addIssue({
        code: "custom",
        path: ["taxRate"],
        message: "Tax rate must be between 0 and 100",
      });
    }
  });

export type SettingsFormValues = z.infer<typeof settingsFormSchema>;
