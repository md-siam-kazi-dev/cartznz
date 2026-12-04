//! Admin coupon CRUD (Phase 5) — PRD section 6.8, DATABASE.md
//! section 14. Checkout-time validation/application lives in
//! `service.rs` (Phase 4) and is reused unchanged; this module only
//! manages the coupon definitions.
//!
//! Delete rule: a coupon that has been used (`usedCount > 0`) cannot
//! be hard-deleted — its redemptions are part of order history — so
//! DELETE returns 409 and the admin deactivates it instead.

use mongodb::bson::{doc, oid::ObjectId, Bson, DateTime, Document};

use crate::{
    common::{
        errors::{AppError, AppResult},
        responses::PaginatedData,
    },
    modules::{
        audit::{model::change_doc, service::AuditService},
        orders::admin::regex_escape,
    },
};

use super::{
    dto::{AdminCouponQuery, CouponResponse, CreateCouponRequest, UpdateCouponRequest},
    model::{normalize_code, Coupon, TYPE_FIXED, TYPE_PERCENTAGE},
    repository::CouponRepository,
};

/// The validated, normalized field set shared by create and update.
#[derive(Debug, Clone, PartialEq)]
pub struct CouponFields {
    pub code: String,
    pub description: String,
    pub discount_type: String,
    pub discount_value: i64,
    pub minimum_order_amount: Option<i64>,
    pub maximum_discount_amount: Option<i64>,
    pub usage_limit: Option<i64>,
    pub per_user_limit: Option<i64>,
    pub starts_at: Option<DateTime>,
    pub expires_at: Option<DateTime>,
    pub is_active: bool,
}

/// Pure field validation for coupon definitions (unit-tested).
/// Mirrors the admin form rules in the frontend.
pub fn validate_coupon_fields(fields: &CouponFields) -> AppResult<()> {
    let code = &fields.code;
    if code.len() < 3 || code.len() > 32 {
        return Err(AppError::Validation(
            "coupon code must be 3–32 characters".into(),
        ));
    }
    if !code
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(AppError::Validation(
            "coupon code may only contain letters, digits, '-' and '_'".into(),
        ));
    }
    match fields.discount_type.as_str() {
        TYPE_PERCENTAGE => {
            if !(1..=100).contains(&fields.discount_value) {
                return Err(AppError::Validation(
                    "percentage discountValue must be between 1 and 100".into(),
                ));
            }
        }
        TYPE_FIXED => {
            if fields.discount_value <= 0 {
                return Err(AppError::Validation(
                    "fixed discountValue must be greater than zero (cents)".into(),
                ));
            }
            if fields.maximum_discount_amount.is_some() {
                return Err(AppError::Validation(
                    "maximumDiscountAmount only applies to percentage coupons".into(),
                ));
            }
        }
        other => {
            return Err(AppError::Validation(format!(
                "discountType must be 'percentage' or 'fixed' (got {other})"
            )));
        }
    }
    if let Some(min) = fields.minimum_order_amount {
        if min < 0 {
            return Err(AppError::Validation(
                "minimumOrderAmount cannot be negative".into(),
            ));
        }
    }
    if let Some(max) = fields.maximum_discount_amount {
        if max <= 0 {
            return Err(AppError::Validation(
                "maximumDiscountAmount must be greater than zero".into(),
            ));
        }
    }
    if let Some(limit) = fields.usage_limit {
        if limit <= 0 {
            return Err(AppError::Validation(
                "usageLimit must be greater than zero".into(),
            ));
        }
    }
    if let Some(per_user) = fields.per_user_limit {
        if per_user <= 0 {
            return Err(AppError::Validation(
                "perUserLimit must be greater than zero".into(),
            ));
        }
        if let Some(limit) = fields.usage_limit {
            if per_user > limit {
                return Err(AppError::Validation(
                    "perUserLimit cannot exceed usageLimit".into(),
                ));
            }
        }
    }
    if let (Some(starts), Some(expires)) = (fields.starts_at, fields.expires_at) {
        if expires <= starts {
            return Err(AppError::Validation(
                "expiresAt must be after startsAt".into(),
            ));
        }
    }
    Ok(())
}

fn parse_datetime(value: &Option<String>, field: &str) -> AppResult<Option<DateTime>> {
    match value {
        None => Ok(None),
        Some(raw) => {
            let parsed = chrono::DateTime::parse_from_rfc3339(raw.trim()).map_err(|_| {
                AppError::Validation(format!("{field} must be an RFC 3339 datetime"))
            })?;
            Ok(Some(DateTime::from_millis(parsed.timestamp_millis())))
        }
    }
}

#[derive(Clone)]
pub struct AdminCouponService {
    coupons: CouponRepository,
    audit: AuditService,
}

impl AdminCouponService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            coupons: CouponRepository::new(db),
            audit: AuditService::new(db),
        }
    }

    fn parse_id(raw: &str) -> AppResult<ObjectId> {
        ObjectId::parse_str(raw)
            .map_err(|_| AppError::NotFound("coupon not found".to_string()))
    }

    async fn load(&self, raw_id: &str) -> AppResult<Coupon> {
        let id = Self::parse_id(raw_id)?;
        self.coupons
            .find_by_id(id)
            .await?
            .ok_or_else(|| AppError::NotFound("coupon not found".to_string()))
    }

    pub async fn create(
        &self,
        admin_id: ObjectId,
        input: CreateCouponRequest,
    ) -> AppResult<CouponResponse> {
        let fields = CouponFields {
            code: normalize_code(&input.code),
            description: input.description.unwrap_or_default().trim().to_string(),
            discount_type: input.discount_type.trim().to_lowercase(),
            discount_value: input.discount_value,
            minimum_order_amount: input.minimum_order_amount,
            maximum_discount_amount: input.maximum_discount_amount,
            usage_limit: input.usage_limit,
            per_user_limit: input.per_user_limit,
            starts_at: parse_datetime(&input.starts_at, "startsAt")?,
            expires_at: parse_datetime(&input.expires_at, "expiresAt")?,
            is_active: input.is_active.unwrap_or(true),
        };
        validate_coupon_fields(&fields)?;
        if self.coupons.find_by_code(&fields.code).await?.is_some() {
            return Err(AppError::Conflict(format!(
                "a coupon with code {} already exists",
                fields.code
            )));
        }
        let now = DateTime::now();
        let coupon = Coupon {
            id: None,
            code: fields.code.clone(),
            description: fields.description,
            discount_type: fields.discount_type,
            discount_value: fields.discount_value,
            minimum_order_amount: fields.minimum_order_amount,
            maximum_discount_amount: fields.maximum_discount_amount,
            usage_limit: fields.usage_limit,
            used_count: 0,
            per_user_limit: fields.per_user_limit,
            starts_at: fields.starts_at,
            expires_at: fields.expires_at,
            is_active: fields.is_active,
            created_at: now,
            updated_at: now,
        };
        let id = match self.coupons.insert(&coupon).await {
            Ok(id) => id,
            // Unique index on `code` raced the pre-check.
            Err(AppError::Database(msg)) if msg.contains("E11000") => {
                return Err(AppError::Conflict(format!(
                    "a coupon with code {} already exists",
                    fields.code
                )))
            }
            Err(err) => return Err(err),
        };
        self.audit
            .record(
                admin_id,
                "coupon.created",
                "coupon",
                fields.code.clone(),
                change_doc(&[("code", Bson::Null, Bson::String(fields.code.clone()))]),
            )
            .await;
        let mut stored = coupon;
        stored.id = Some(id);
        Ok(CouponResponse::from(&stored))
    }

    pub async fn list(
        &self,
        query: &AdminCouponQuery,
    ) -> AppResult<PaginatedData<CouponResponse>> {
        let mut conditions: Vec<Document> = Vec::new();
        if let Some(active) = query.is_active {
            conditions.push(doc! { "isActive": active });
        }
        if let Some(q) = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
            conditions.push(doc! {
                "code": { "$regex": regex_escape(&normalize_code(q)), "$options": "i" }
            });
        }
        let filter = if conditions.is_empty() {
            doc! {}
        } else {
            doc! { "$and": conditions }
        };
        let pagination = query.pagination();
        let (coupons, total) = self
            .coupons
            .list_admin(filter, pagination.skip(), pagination.limit())
            .await?;
        Ok(PaginatedData {
            items: coupons.iter().map(CouponResponse::from).collect(),
            pagination: pagination.meta(total),
        })
    }

    pub async fn get(&self, raw_id: &str) -> AppResult<CouponResponse> {
        let coupon = self.load(raw_id).await?;
        Ok(CouponResponse::from(&coupon))
    }

    pub async fn update(
        &self,
        admin_id: ObjectId,
        raw_id: &str,
        input: UpdateCouponRequest,
    ) -> AppResult<CouponResponse> {
        let mut coupon = self.load(raw_id).await?;
        let mut fields = CouponFields {
            code: coupon.code.clone(),
            description: coupon.description.clone(),
            discount_type: coupon.discount_type.clone(),
            discount_value: coupon.discount_value,
            minimum_order_amount: coupon.minimum_order_amount,
            maximum_discount_amount: coupon.maximum_discount_amount,
            usage_limit: coupon.usage_limit,
            per_user_limit: coupon.per_user_limit,
            starts_at: coupon.starts_at,
            expires_at: coupon.expires_at,
            is_active: coupon.is_active,
        };
        if let Some(code) = &input.code {
            fields.code = normalize_code(code);
        }
        if let Some(description) = &input.description {
            fields.description = description.trim().to_string();
        }
        if let Some(t) = &input.discount_type {
            fields.discount_type = t.trim().to_lowercase();
        }
        if let Some(v) = input.discount_value {
            fields.discount_value = v;
        }
        if let Some(v) = input.minimum_order_amount {
            fields.minimum_order_amount = v;
        }
        if let Some(v) = input.maximum_discount_amount {
            fields.maximum_discount_amount = v;
        }
        if let Some(v) = input.usage_limit {
            fields.usage_limit = v;
        }
        if let Some(v) = input.per_user_limit {
            fields.per_user_limit = v;
        }
        if let Some(v) = &input.starts_at {
            fields.starts_at = parse_datetime(&v.clone(), "startsAt")?;
        }
        if let Some(v) = &input.expires_at {
            fields.expires_at = parse_datetime(&v.clone(), "expiresAt")?;
        }
        if let Some(active) = input.is_active {
            fields.is_active = active;
        }
        validate_coupon_fields(&fields)?;

        if fields.code != coupon.code {
            if let Some(existing) = self.coupons.find_by_code(&fields.code).await? {
                if existing.id != coupon.id {
                    return Err(AppError::Conflict(format!(
                        "a coupon with code {} already exists",
                        fields.code
                    )));
                }
            }
        }

        let previous_active = coupon.is_active;
        coupon.code = fields.code.clone();
        coupon.description = fields.description;
        coupon.discount_type = fields.discount_type;
        coupon.discount_value = fields.discount_value;
        coupon.minimum_order_amount = fields.minimum_order_amount;
        coupon.maximum_discount_amount = fields.maximum_discount_amount;
        coupon.usage_limit = fields.usage_limit;
        coupon.per_user_limit = fields.per_user_limit;
        coupon.starts_at = fields.starts_at;
        coupon.expires_at = fields.expires_at;
        coupon.is_active = fields.is_active;
        coupon.updated_at = DateTime::now();
        self.coupons.replace(&coupon).await?;

        self.audit
            .record(
                admin_id,
                "coupon.updated",
                "coupon",
                fields.code.clone(),
                change_doc(&[(
                    "isActive",
                    Bson::Boolean(previous_active),
                    Bson::Boolean(fields.is_active),
                )]),
            )
            .await;
        Ok(CouponResponse::from(&coupon))
    }

    pub async fn delete(&self, admin_id: ObjectId, raw_id: &str) -> AppResult<()> {
        let coupon = self.load(raw_id).await?;
        if coupon.used_count > 0 {
            return Err(AppError::Conflict(format!(
                "coupon {} has been used {} time(s) and cannot be deleted; deactivate it instead",
                coupon.code, coupon.used_count
            )));
        }
        let code = coupon.code.clone();
        self.coupons.delete(coupon.id.unwrap_or_default()).await?;
        self.audit
            .record(
                admin_id,
                "coupon.deleted",
                "coupon",
                code.clone(),
                change_doc(&[("code", Bson::String(code), Bson::Null)]),
            )
            .await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fields() -> CouponFields {
        CouponFields {
            code: "WELCOME10".to_string(),
            description: String::new(),
            discount_type: TYPE_PERCENTAGE.to_string(),
            discount_value: 10,
            minimum_order_amount: None,
            maximum_discount_amount: None,
            usage_limit: None,
            per_user_limit: None,
            starts_at: None,
            expires_at: None,
            is_active: true,
        }
    }

    #[test]
    fn valid_percentage_and_fixed() {
        assert!(validate_coupon_fields(&fields()).is_ok());
        let mut f = fields();
        f.discount_type = TYPE_FIXED.to_string();
        f.discount_value = 500;
        assert!(validate_coupon_fields(&f).is_ok());
    }

    #[test]
    fn percentage_bounds() {
        let mut f = fields();
        f.discount_value = 0;
        assert!(validate_coupon_fields(&f).is_err());
        f.discount_value = 101;
        assert!(validate_coupon_fields(&f).is_err());
        f.discount_value = 100;
        assert!(validate_coupon_fields(&f).is_ok());
    }

    #[test]
    fn fixed_rules() {
        let mut f = fields();
        f.discount_type = TYPE_FIXED.to_string();
        f.discount_value = 0;
        assert!(validate_coupon_fields(&f).is_err());
        f.discount_value = 500;
        f.maximum_discount_amount = Some(100);
        assert!(validate_coupon_fields(&f).is_err()); // cap is percentage-only
    }

    #[test]
    fn code_rules() {
        let mut f = fields();
        f.code = "AB".to_string();
        assert!(validate_coupon_fields(&f).is_err());
        f.code = "HAS SPACE".to_string();
        assert!(validate_coupon_fields(&f).is_err());
        f.code = "OK-CODE_1".to_string();
        assert!(validate_coupon_fields(&f).is_ok());
    }

    #[test]
    fn window_and_limit_rules() {
        let mut f = fields();
        let start = DateTime::from_millis(2_000_000);
        let end = DateTime::from_millis(1_000_000);
        f.starts_at = Some(start);
        f.expires_at = Some(end);
        assert!(validate_coupon_fields(&f).is_err()); // expires before starts
        f.expires_at = Some(DateTime::from_millis(3_000_000));
        assert!(validate_coupon_fields(&f).is_ok());

        let mut f = fields();
        f.usage_limit = Some(5);
        f.per_user_limit = Some(6);
        assert!(validate_coupon_fields(&f).is_err());
        f.per_user_limit = Some(5);
        assert!(validate_coupon_fields(&f).is_ok());
    }
}
