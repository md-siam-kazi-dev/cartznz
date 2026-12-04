use futures_util::TryStreamExt;
use mongodb::{
    bson::{doc, oid::ObjectId, DateTime, Document},
    options::{FindOptions, FindOneAndUpdateOptions, ReturnDocument},
    Collection,
};

use crate::common::errors::AppResult;

use super::model::Order;

#[derive(Clone)]
pub struct OrderRepository {
    collection: Collection<Order>,
    counters: Collection<Document>,
}

impl OrderRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<Order>("orders"),
            counters: db.collection::<Document>("counters"),
        }
    }

    pub async fn insert(&self, order: &Order) -> AppResult<ObjectId> {
        let result = self.collection.insert_one(order).await?;
        result.inserted_id.as_object_id().ok_or_else(|| {
            crate::common::errors::AppError::Internal("missing inserted id".into())
        })
    }

    pub async fn find_by_id(&self, id: ObjectId) -> AppResult<Option<Order>> {
        Ok(self.collection.find_one(doc! { "_id": id }).await?)
    }

    pub async fn find_by_idempotency(
        &self,
        user_id: ObjectId,
        idempotency_key: &str,
    ) -> AppResult<Option<Order>> {
        Ok(self
            .collection
            .find_one(doc! { "userId": user_id, "idempotencyKey": idempotency_key })
            .await?)
    }

    pub async fn replace(&self, order: &Order) -> AppResult<()> {
        let id = order.id.ok_or_else(|| {
            crate::common::errors::AppError::Internal("order has no id".into())
        })?;
        self.collection
            .replace_one(doc! { "_id": id }, order)
            .await?;
        Ok(())
    }

    pub async fn delete(&self, id: ObjectId) -> AppResult<()> {
        self.collection.delete_one(doc! { "_id": id }).await?;
        Ok(())
    }

    pub async fn list_for_user(
        &self,
        user_id: ObjectId,
        skip: u64,
        limit: u64,
    ) -> AppResult<(Vec<Order>, u64)> {
        let filter = doc! { "userId": user_id };
        let total = self.collection.count_documents(filter.clone()).await?;
        let options = FindOptions::builder()
            .sort(doc! { "createdAt": -1 })
            .skip(skip)
            .limit(limit as i64)
            .build();
        let cursor = self.collection.find(filter).with_options(options).await?;
        let items: Vec<Order> = cursor.try_collect().await?;
        Ok((items, total))
    }

    /// Admin listing (Phase 5): arbitrary filter built by the admin
    /// service (search, status, payment status, date range).
    pub async fn list_admin(
        &self,
        filter: Document,
        skip: u64,
        limit: u64,
    ) -> AppResult<(Vec<Order>, u64)> {
        let total = self.collection.count_documents(filter.clone()).await?;
        let options = FindOptions::builder()
            .sort(doc! { "createdAt": -1 })
            .skip(skip)
            .limit(limit as i64)
            .build();
        let cursor = self.collection.find(filter).with_options(options).await?;
        let items: Vec<Order> = cursor.try_collect().await?;
        Ok((items, total))
    }

    /// Every order in the store (dashboard aggregations run in Rust —
    /// see the analytics module; MVP order volumes make this the
    /// simplest correct approach).
    pub async fn list_all(&self) -> AppResult<Vec<Order>> {
        let options = FindOptions::builder()
            .sort(doc! { "createdAt": -1 })
            .build();
        let cursor = self.collection.find(doc! {}).with_options(options).await?;
        Ok(cursor.try_collect().await?)
    }

    /// Per-customer aggregates for the admin customer views:
    /// (total order count, paid order count, total spent in cents).
    /// "Spent" counts orders whose payment status is paid or
    /// partially refunded, at their snapshot totals.
    pub async fn stats_for_user(&self, user_id: ObjectId) -> AppResult<(u64, u64, i64)> {
        let cursor = self
            .collection
            .find(doc! { "userId": user_id })
            .await?;
        let orders: Vec<Order> = cursor.try_collect().await?;
        let total = orders.len() as u64;
        let (mut paid_count, mut spent) = (0u64, 0i64);
        for order in &orders {
            if order.payment_status == super::model::PAYMENT_PAID
                || order.payment_status == super::model::PAYMENT_PARTIALLY_REFUNDED
            {
                paid_count += 1;
                spent += order.pricing.total;
            }
        }
        Ok((total, paid_count, spent))
    }

    /// The customer's delivered order containing `product_id`, if any —
    /// the verified-purchase check for reviews (PRD section 5.8).
    pub async fn find_delivered_with_product(
        &self,
        user_id: ObjectId,
        product_id: ObjectId,
    ) -> AppResult<Option<Order>> {
        Ok(self
            .collection
            .find_one(doc! {
                "userId": user_id,
                "orderStatus": super::model::ORDER_DELIVERED,
                "items.productId": product_id,
            })
            .await?)
    }

    /// Next value of a named atomic counter (DATABASE.md section
    /// 11.5): used for the daily order-number sequence so concurrent
    /// checkouts can never mint the same order number.
    pub async fn next_sequence(&self, counter_key: &str) -> AppResult<i64> {
        let options = FindOneAndUpdateOptions::builder()
            .upsert(true)
            .return_document(ReturnDocument::After)
            .build();
        let updated = self
            .counters
            .find_one_and_update(
                doc! { "_id": counter_key },
                doc! { "$inc": { "seq": 1 }, "$set": { "updatedAt": DateTime::now() } },
            )
            .with_options(options)
            .await?
            .ok_or_else(|| {
                crate::common::errors::AppError::Internal("counter update failed".into())
            })?;
        Ok(updated.get_i64("seq").unwrap_or(1))
    }
}
