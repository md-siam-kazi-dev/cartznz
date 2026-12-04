use mongodb::bson::{oid::ObjectId, DateTime};

use crate::common::errors::{AppError, AppResult};

use super::{
    model::{normalize_code, Coupon},
    repository::CouponRepository,
};

#[derive(Clone)]
pub struct CouponService {
    coupons: CouponRepository,
}

impl CouponService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            coupons: CouponRepository::new(db),
        }
    }

    pub fn repository(&self) -> &CouponRepository {
        &self.coupons
    }

    /// Validate a coupon for a user against a cart subtotal, following
    /// DATABASE.md section 14.3. Pure rule checks live in
    /// `check_coupon_rules` so they are unit-testable without a DB.
    pub async fn validate_for_subtotal(
        &self,
        code: &str,
        user_id: ObjectId,
        subtotal_cents: i64,
    ) -> AppResult<Coupon> {
        let normalized = normalize_code(code);
        let coupon = self
            .coupons
            .find_by_code(&normalized)
            .await?
            .ok_or_else(|| AppError::Validation("coupon code is not valid".to_string()))?;
        let user_redemptions = self
            .coupons
            .count_user_redemptions(coupon.id.unwrap_or_default(), user_id)
            .await?;
        check_coupon_rules(&coupon, subtotal_cents, user_redemptions, DateTime::now())?;
        Ok(coupon)
    }
}

/// The DATABASE.md section 14.3 rule set, in order. `now` is a
/// parameter so tests can pin the validity window.
pub fn check_coupon_rules(
    coupon: &Coupon,
    subtotal_cents: i64,
    user_redemptions: u64,
    now: DateTime,
) -> AppResult<()> {
    if !coupon.is_active {
        return Err(AppError::Validation("this coupon is no longer active".into()));
    }
    if let Some(starts_at) = coupon.starts_at {
        if now < starts_at {
            return Err(AppError::Validation("this coupon is not valid yet".into()));
        }
    }
    if let Some(expires_at) = coupon.expires_at {
        if now > expires_at {
            return Err(AppError::Validation("this coupon has expired".into()));
        }
    }
    if let Some(minimum) = coupon.minimum_order_amount {
        if subtotal_cents < minimum {
            return Err(AppError::Validation(format!(
                "this coupon requires a minimum order of {} cents",
                minimum
            )));
        }
    }
    if let Some(limit) = coupon.usage_limit {
        if coupon.used_count >= limit {
            return Err(AppError::Validation(
                "this coupon has reached its usage limit".into(),
            ));
        }
    }
    if let Some(per_user) = coupon.per_user_limit {
        if user_redemptions >= per_user as u64 {
            return Err(AppError::Validation(
                "you have already used this coupon".into(),
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::coupons::model::TYPE_PERCENTAGE;

    fn coupon() -> Coupon {
        Coupon {
            id: Some(ObjectId::new()),
            code: "WELCOME10".to_string(),
            description: String::new(),
            discount_type: TYPE_PERCENTAGE.to_string(),
            discount_value: 10,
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
    fn valid_coupon_passes() {
        assert!(check_coupon_rules(&coupon(), 5_000, 0, DateTime::now()).is_ok());
    }

    #[test]
    fn inactive_coupon_fails() {
        let mut c = coupon();
        c.is_active = false;
        assert!(check_coupon_rules(&c, 5_000, 0, DateTime::now()).is_err());
    }

    #[test]
    fn expired_coupon_fails() {
        let mut c = coupon();
        c.expires_at = Some(DateTime::from_millis(1_000));
        assert!(check_coupon_rules(&c, 5_000, 0, DateTime::now()).is_err());
    }

    #[test]
    fn minimum_order_enforced() {
        let mut c = coupon();
        c.minimum_order_amount = Some(10_000);
        assert!(check_coupon_rules(&c, 9_999, 0, DateTime::now()).is_err());
        assert!(check_coupon_rules(&c, 10_000, 0, DateTime::now()).is_ok());
    }

    #[test]
    fn global_and_per_user_limits_enforced() {
        let mut c = coupon();
        c.usage_limit = Some(3);
        c.used_count = 3;
        assert!(check_coupon_rules(&c, 5_000, 0, DateTime::now()).is_err());

        let mut c = coupon();
        c.per_user_limit = Some(1);
        assert!(check_coupon_rules(&c, 5_000, 1, DateTime::now()).is_err());
        assert!(check_coupon_rules(&c, 5_000, 0, DateTime::now()).is_ok());
    }

    #[test]
    fn code_normalization() {
        assert_eq!(normalize_code(" welcome10 "), "WELCOME10");
    }
}
