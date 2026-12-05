//! Server-side pricing — the ONLY place order totals are computed
//! (PRD section 10.1, ARCHITECTURE.md section 8.3). The frontend may
//! display estimates, but every cent charged comes from here. All
//! amounts are integer USD cents; the only float is the tax *rate*
//! (a percentage from the store settings), whose result is rounded
//! back to whole cents.

use serde::{Deserialize, Serialize};

use crate::{
    common::errors::{AppError, AppResult},
    config::AppConfig,
    modules::coupons::model::{Coupon, TYPE_FIXED, TYPE_PERCENTAGE},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Pricing {
    pub subtotal: i64,
    pub discount: i64,
    pub shipping_cost: i64,
    /// Tax is stored on every order for reporting. It comes from the
    /// store settings (DATABASE.md section 18) and is 0 while tax is
    /// disabled there — the default.
    pub tax: i64,
    pub total: i64,
    pub currency: String,
}

impl Pricing {
    pub fn subtotal_of(lines: &[(i64, i64)]) -> i64 {
        lines.iter().map(|(unit_price, qty)| unit_price * qty).sum()
    }
}

/// Discount a coupon yields at a subtotal (DATABASE.md section 14.3
/// rules 7–8): percentage discounts respect the coupon's maximum cap;
/// the result never exceeds the subtotal and never goes negative.
pub fn compute_discount(coupon: &Coupon, subtotal: i64) -> AppResult<i64> {
    if subtotal <= 0 {
        return Err(AppError::Validation(
            "a coupon cannot be applied to an empty order".into(),
        ));
    }
    if let Some(minimum) = coupon.minimum_order_amount {
        if subtotal < minimum {
            return Err(AppError::Validation(format!(
                "coupon {} requires a minimum order of {} cents",
                coupon.code, minimum
            )));
        }
    }
    let raw = match coupon.discount_type.as_str() {
        TYPE_PERCENTAGE => {
            if !(0..=100).contains(&coupon.discount_value) {
                return Err(AppError::Internal(format!(
                    "coupon {} has an invalid percentage {}",
                    coupon.code, coupon.discount_value
                )));
            }
            subtotal * coupon.discount_value / 100
        }
        TYPE_FIXED => coupon.discount_value,
        other => {
            return Err(AppError::Internal(format!(
                "coupon {} has an unknown discount type {other}",
                coupon.code
            )))
        }
    };
    let capped = match coupon.maximum_discount_amount {
        Some(max) => raw.min(max),
        None => raw,
    };
    Ok(capped.clamp(0, subtotal))
}

/// Shipping for a post-discount subtotal: free at or above the
/// free-shipping threshold, otherwise the configured flat rate. An
/// order with nothing payable (subtotal 0) ships for 0.
pub fn shipping_for(post_discount_subtotal: i64, flat_rate: i64, free_threshold: i64) -> i64 {
    if post_discount_subtotal <= 0 {
        return 0;
    }
    if post_discount_subtotal >= free_threshold {
        0
    } else {
        flat_rate
    }
}

/// The pricing inputs that come from the store settings
/// (DATABASE.md section 18). The caller resolves them from the
/// stored settings document when one exists and falls back to the
/// AppConfig env values (tax disabled) otherwise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PricingConfig {
    pub flat_rate_cents: i64,
    pub free_threshold_cents: i64,
    pub tax_enabled: bool,
    /// Percentage rate, 0–100 (e.g. 7.5 means 7.5%).
    pub tax_rate_percent: f64,
}

impl From<&AppConfig> for PricingConfig {
    fn from(config: &AppConfig) -> Self {
        Self {
            flat_rate_cents: config.shipping_flat_rate_cents,
            free_threshold_cents: config.free_shipping_threshold_cents,
            tax_enabled: false,
            tax_rate_percent: 0.0,
        }
    }
}

/// Full pricing for validated lines and an optional (already
/// rule-validated) coupon.
pub fn price_order(
    subtotal: i64,
    coupon: Option<&Coupon>,
    config: &PricingConfig,
) -> AppResult<Pricing> {
    let discount = match coupon {
        Some(coupon) => compute_discount(coupon, subtotal)?,
        None => 0,
    };
    let shipping = shipping_for(
        subtotal - discount,
        config.flat_rate_cents,
        config.free_threshold_cents,
    );
    // Tax applies to the discounted subtotal, rounded to whole cents.
    let tax = if config.tax_enabled {
        ((subtotal - discount) as f64 * config.tax_rate_percent / 100.0).round() as i64
    } else {
        0
    };
    Ok(Pricing {
        subtotal,
        discount,
        shipping_cost: shipping,
        tax,
        total: subtotal - discount + shipping + tax,
        currency: "USD".to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::coupons::model::TYPE_PERCENTAGE;
    use mongodb::bson::{oid::ObjectId, DateTime};

    fn coupon(discount_type: &str, value: i64) -> Coupon {
        Coupon {
            id: Some(ObjectId::new()),
            code: "TEST".to_string(),
            description: String::new(),
            discount_type: discount_type.to_string(),
            discount_value: value,
            minimum_order_amount: None,
            maximum_discount_amount: None,
            usage_limit: None,
            used_count: 0,
            per_user_limit: None,
            starts_at: None,
            expires_at: None,
            is_active: true,
            created_at: DateTime::now(),
            updated_at: DateTime::now(),
        }
    }

    #[test]
    fn percentage_discount_basic() {
        let c = coupon(TYPE_PERCENTAGE, 10);
        assert_eq!(compute_discount(&c, 10_000).unwrap(), 1_000);
    }

    #[test]
    fn percentage_discount_respects_max_cap() {
        let mut c = coupon(TYPE_PERCENTAGE, 50);
        c.maximum_discount_amount = Some(2_000);
        assert_eq!(compute_discount(&c, 10_000).unwrap(), 2_000);
    }

    #[test]
    fn fixed_discount_clamps_to_subtotal() {
        let c = coupon(TYPE_FIXED, 99_999);
        assert_eq!(compute_discount(&c, 4_500).unwrap(), 4_500);
    }

    #[test]
    fn percentage_never_exceeds_subtotal() {
        let c = coupon(TYPE_PERCENTAGE, 100);
        assert_eq!(compute_discount(&c, 3_333).unwrap(), 3_333);
    }

    #[test]
    fn minimum_order_amount_enforced() {
        let mut c = coupon(TYPE_PERCENTAGE, 10);
        c.minimum_order_amount = Some(5_000);
        assert!(compute_discount(&c, 4_999).is_err());
        assert_eq!(compute_discount(&c, 5_000).unwrap(), 500);
    }

    #[test]
    fn free_shipping_at_exact_threshold() {
        // Post-discount subtotal of exactly 7500 cents ships free.
        assert_eq!(shipping_for(7_500, 999, 7_500), 0);
        assert_eq!(shipping_for(7_499, 999, 7_500), 999);
        assert_eq!(shipping_for(0, 999, 7_500), 0);
        assert_eq!(shipping_for(100, 999, 7_500), 999);
    }

    #[test]
    fn total_math_with_discount_and_shipping() {
        // 6000 subtotal, 10% off = 600 discount -> 5400 post-discount,
        // below the 7500 threshold -> +999 shipping.
        let subtotal = 6_000;
        let discount = compute_discount(&coupon(TYPE_PERCENTAGE, 10), subtotal).unwrap();
        let shipping = shipping_for(subtotal - discount, 999, 7_500);
        assert_eq!(discount, 600);
        assert_eq!(shipping, 999);
        assert_eq!(subtotal - discount + shipping, 6_399);
    }

    fn default_pricing_config() -> PricingConfig {
        // The section 18 defaults — identical to the legacy AppConfig
        // env defaults (999 / 7500 / tax disabled).
        PricingConfig {
            flat_rate_cents: 999,
            free_threshold_cents: 7_500,
            tax_enabled: false,
            tax_rate_percent: 0.0,
        }
    }

    #[test]
    fn price_order_defaults_reproduce_legacy_numbers() {
        let config = default_pricing_config();
        // Below the threshold: flat rate applies, tax stays 0.
        let p = price_order(6_000, None, &config).unwrap();
        assert_eq!(p.discount, 0);
        assert_eq!(p.shipping_cost, 999);
        assert_eq!(p.tax, 0);
        assert_eq!(p.total, 6_999);
        // At the threshold: free shipping.
        let p = price_order(7_500, None, &config).unwrap();
        assert_eq!(p.shipping_cost, 0);
        assert_eq!(p.total, 7_500);
        // With a coupon: 6000 - 10% = 5400 post-discount -> +999.
        let p = price_order(6_000, Some(&coupon(TYPE_PERCENTAGE, 10)), &config).unwrap();
        assert_eq!(p.discount, 600);
        assert_eq!(p.shipping_cost, 999);
        assert_eq!(p.tax, 0);
        assert_eq!(p.total, 6_399);
    }

    #[test]
    fn price_order_free_shipping_from_custom_threshold() {
        let config = PricingConfig {
            flat_rate_cents: 499,
            free_threshold_cents: 5_000,
            ..default_pricing_config()
        };
        let p = price_order(4_999, None, &config).unwrap();
        assert_eq!(p.shipping_cost, 499);
        assert_eq!(p.total, 5_498);
        let p = price_order(5_000, None, &config).unwrap();
        assert_eq!(p.shipping_cost, 0);
        assert_eq!(p.total, 5_000);
    }

    #[test]
    fn price_order_tax_on_discounted_subtotal() {
        let config = PricingConfig {
            tax_enabled: true,
            tax_rate_percent: 7.5,
            ..default_pricing_config()
        };
        // 10000 - 10% coupon = 9000 taxable; 7.5% of 9000 = 675.
        // 9000 >= 7500 threshold -> free shipping.
        let p = price_order(10_000, Some(&coupon(TYPE_PERCENTAGE, 10)), &config).unwrap();
        assert_eq!(p.discount, 1_000);
        assert_eq!(p.shipping_cost, 0);
        assert_eq!(p.tax, 675);
        assert_eq!(p.total, 9_675);
    }

    #[test]
    fn price_order_tax_rounds_to_whole_cents() {
        let config = PricingConfig {
            tax_enabled: true,
            tax_rate_percent: 10.0,
            ..default_pricing_config()
        };
        // 10% of 3333 = 333.3 -> 333.
        let p = price_order(3_333, None, &config).unwrap();
        assert_eq!(p.tax, 333);
        assert_eq!(p.total, 3_333 + 999 + 333);

        // 5% of 1050 = 52.5 -> 53 (half rounds away from zero).
        let config = PricingConfig {
            tax_rate_percent: 5.0,
            ..config
        };
        let p = price_order(1_050, None, &config).unwrap();
        assert_eq!(p.tax, 53);
    }

    #[test]
    fn discount_can_unlock_or_block_free_shipping() {
        // 8000 - 10% = 7200 post-discount -> still pays shipping.
        let discount = compute_discount(&coupon(TYPE_PERCENTAGE, 10), 8_000).unwrap();
        assert_eq!(shipping_for(8_000 - discount, 999, 7_500), 999);
        // 8334 - 10% = 7501 (integer division) -> free.
        let discount = compute_discount(&coupon(TYPE_PERCENTAGE, 10), 8_334).unwrap();
        assert_eq!(shipping_for(8_334 - discount, 999, 7_500), 0);
    }
}
