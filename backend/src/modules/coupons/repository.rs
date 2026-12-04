use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    Collection,
};

use crate::common::errors::AppResult;

use super::model::{Coupon, CouponRedemption};

#[derive(Clone)]
pub struct CouponRepository {
    coupons: Collection<Coupon>,
    redemptions: Collection<CouponRedemption>,
}

impl CouponRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            coupons: db.collection::<Coupon>("coupons"),
            redemptions: db.collection::<CouponRedemption>("coupon_redemptions"),
        }
    }

    /// Every coupon (Phase 6 analytics aggregations).
    pub async fn list_all_coupons(&self) -> AppResult<Vec<Coupon>> {
        use futures_util::TryStreamExt;
        let cursor = self.coupons.find(doc! {}).await?;
        Ok(cursor.try_collect().await?)
    }

    /// Every coupon redemption (Phase 6 analytics aggregations).
    pub async fn list_all_redemptions(&self) -> AppResult<Vec<CouponRedemption>> {
        use futures_util::TryStreamExt;
        let cursor = self.redemptions.find(doc! {}).await?;
        Ok(cursor.try_collect().await?)
    }

    pub async fn find_by_code(&self, normalized_code: &str) -> AppResult<Option<Coupon>> {
        Ok(self
            .coupons
            .find_one(doc! { "code": normalized_code })
            .await?)
    }

    // --- Admin CRUD (Phase 5) ---

    pub async fn insert(&self, coupon: &Coupon) -> AppResult<ObjectId> {
        let result = self.coupons.insert_one(coupon).await?;
        result.inserted_id.as_object_id().ok_or_else(|| {
            crate::common::errors::AppError::Internal("missing inserted id".into())
        })
    }

    pub async fn find_by_id(&self, id: ObjectId) -> AppResult<Option<Coupon>> {
        Ok(self.coupons.find_one(doc! { "_id": id }).await?)
    }

    pub async fn list_admin(
        &self,
        filter: mongodb::bson::Document,
        skip: u64,
        limit: u64,
    ) -> AppResult<(Vec<Coupon>, u64)> {
        use futures_util::TryStreamExt;
        use mongodb::options::FindOptions;
        let total = self.coupons.count_documents(filter.clone()).await?;
        let options = FindOptions::builder()
            .sort(doc! { "createdAt": -1 })
            .skip(skip)
            .limit(limit as i64)
            .build();
        let cursor = self.coupons.find(filter).with_options(options).await?;
        let items: Vec<Coupon> = cursor.try_collect().await?;
        Ok((items, total))
    }

    pub async fn replace(&self, coupon: &Coupon) -> AppResult<()> {
        let id = coupon.id.unwrap_or_default();
        self.coupons.replace_one(doc! { "_id": id }, coupon).await?;
        Ok(())
    }

    pub async fn delete(&self, id: ObjectId) -> AppResult<()> {
        self.coupons.delete_one(doc! { "_id": id }).await?;
        Ok(())
    }

    pub async fn count_user_redemptions(
        &self,
        coupon_id: ObjectId,
        user_id: ObjectId,
    ) -> AppResult<u64> {
        Ok(self
            .redemptions
            .count_documents(doc! { "couponId": coupon_id, "userId": user_id })
            .await?)
    }

    /// Atomically claim one use of the coupon: the filter re-checks the
    /// global usage limit so concurrent checkouts cannot exceed it
    /// (DATABASE.md section 14.3). Returns false when the limit has
    /// been reached.
    pub async fn try_increment_used(&self, coupon_id: ObjectId) -> AppResult<bool> {
        let result = self
            .coupons
            .update_one(
                doc! {
                    "_id": coupon_id,
                    "isActive": true,
                    "$or": [
                        { "usageLimit": null },
                        { "$expr": { "$lt": ["$usedCount", "$usageLimit"] } },
                    ],
                },
                doc! { "$inc": { "usedCount": 1 }, "$set": { "updatedAt": DateTime::now() } },
            )
            .await?;
        Ok(result.modified_count == 1)
    }

    /// Give back one claimed use (compensating action for failed order
    /// creation, cancellation, or payment failure).
    pub async fn decrement_used(&self, coupon_id: ObjectId) -> AppResult<()> {
        self.coupons
            .update_one(
                doc! { "_id": coupon_id, "usedCount": { "$gt": 0 } },
                doc! { "$inc": { "usedCount": -1 }, "$set": { "updatedAt": DateTime::now() } },
            )
            .await?;
        Ok(())
    }

    pub async fn insert_redemption(&self, redemption: &CouponRedemption) -> AppResult<ObjectId> {
        let result = self.redemptions.insert_one(redemption).await?;
        result.inserted_id.as_object_id().ok_or_else(|| {
            crate::common::errors::AppError::Internal("missing inserted id".into())
        })
    }

    pub async fn find_redemption_by_order(
        &self,
        order_id: ObjectId,
    ) -> AppResult<Option<CouponRedemption>> {
        Ok(self
            .redemptions
            .find_one(doc! { "orderId": order_id })
            .await?)
    }

    pub async fn delete_redemption_by_order(&self, order_id: ObjectId) -> AppResult<()> {
        self.redemptions
            .delete_one(doc! { "orderId": order_id })
            .await?;
        Ok(())
    }
}
