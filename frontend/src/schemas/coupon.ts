import { z } from "zod";

/**
 * Coupon form schema — mirrors the backend validation in
 * `coupons/admin.rs::validate_coupon_fields` (DATABASE.md section 14).
 * Money fields are entered in dollars in the form and converted to
 * integer cents on submit; `discount_value` is a whole percent for
 * percentage coupons and dollars for fixed coupons.
 */
export const couponFormSchema = z
  .object({
    code: z
      .string()
      .trim()
      .min(3, "Code must be 3–32 characters")
      .max(32, "Code must be 3–32 characters")
      .regex(
        /^[A-Za-z0-9_-]+$/,
        "Code may only contain letters, digits, '-' and '_'",
      ),
    description: z.string().trim().max(500).optional(),
    discount_type: z.enum(["percentage", "fixed"]),
    discount_value: z.string().trim().min(1, "Discount value is required"),
    minimum_order_amount: z.string().trim().optional(),
    maximum_discount_amount: z.string().trim().optional(),
    usage_limit: z.string().trim().optional(),
    per_user_limit: z.string().trim().optional(),
    starts_at: z.string().optional(),
    expires_at: z.string().optional(),
    is_active: z.boolean(),
  })
  .superRefine((values, ctx) => {
    const value = Number(values.discount_value);
    if (values.discount_type === "percentage") {
      if (!Number.isInteger(value) || value < 1 || value > 100) {
        ctx.addIssue({
          code: "custom",
          path: ["discount_value"],
          message: "Percentage must be a whole number between 1 and 100",
        });
      }
    } else if (!Number.isFinite(value) || value <= 0) {
      ctx.addIssue({
        code: "custom",
        path: ["discount_value"],
        message: "Fixed discount must be greater than $0.00",
      });
    }

    if (
      values.discount_type === "fixed" &&
      values.maximum_discount_amount &&
      values.maximum_discount_amount !== ""
    ) {
      ctx.addIssue({
        code: "custom",
        path: ["maximum_discount_amount"],
        message: "Maximum discount only applies to percentage coupons",
      });
    }

    for (const field of [
      "minimum_order_amount",
      "maximum_discount_amount",
    ] as const) {
      const raw = values[field];
      if (raw && raw !== "" && (!Number.isFinite(Number(raw)) || Number(raw) < 0)) {
        ctx.addIssue({
          code: "custom",
          path: [field],
          message: "Enter a valid amount",
        });
      }
    }
    for (const field of ["usage_limit", "per_user_limit"] as const) {
      const raw = values[field];
      if (raw && raw !== "" && (!Number.isInteger(Number(raw)) || Number(raw) <= 0)) {
        ctx.addIssue({
          code: "custom",
          path: [field],
          message: "Must be a positive whole number",
        });
      }
    }
    if (
      values.usage_limit &&
      values.per_user_limit &&
      Number(values.per_user_limit) > Number(values.usage_limit)
    ) {
      ctx.addIssue({
        code: "custom",
        path: ["per_user_limit"],
        message: "Per-user limit cannot exceed the total usage limit",
      });
    }
    if (values.starts_at && values.expires_at) {
      if (new Date(values.expires_at) <= new Date(values.starts_at)) {
        ctx.addIssue({
          code: "custom",
          path: ["expires_at"],
          message: "Expiry must be after the start",
        });
      }
    }
  });

export type CouponFormValues = z.infer<typeof couponFormSchema>;
