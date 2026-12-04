use mongodb::{
    bson::{doc, oid::ObjectId, DateTime, Document},
    Collection,
};

use crate::common::errors::AppResult;

use super::model::Payment;

#[derive(Clone)]
pub struct PaymentRepository {
    collection: Collection<Payment>,
    events: Collection<Document>,
}

impl PaymentRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<Payment>("payments"),
            events: db.collection::<Document>("stripe_events"),
        }
    }

    pub async fn insert(&self, payment: &Payment) -> AppResult<ObjectId> {
        let result = self.collection.insert_one(payment).await?;
        result.inserted_id.as_object_id().ok_or_else(|| {
            crate::common::errors::AppError::Internal("missing inserted id".into())
        })
    }

    pub async fn find_by_id(&self, id: ObjectId) -> AppResult<Option<Payment>> {
        Ok(self.collection.find_one(doc! { "_id": id }).await?)
    }

    pub async fn find_by_order(&self, order_id: ObjectId) -> AppResult<Option<Payment>> {
        Ok(self
            .collection
            .find_one(doc! { "orderId": order_id })
            .await?)
    }

    pub async fn find_by_intent(&self, intent_id: &str) -> AppResult<Option<Payment>> {
        Ok(self
            .collection
            .find_one(doc! { "providerTransactionId": intent_id })
            .await?)
    }

    pub async fn set_intent(&self, id: ObjectId, intent_id: &str) -> AppResult<()> {
        self.collection
            .update_one(
                doc! { "_id": id },
                doc! {
                    "$set": {
                        "providerTransactionId": intent_id,
                        "updatedAt": DateTime::now(),
                    }
                },
            )
            .await?;
        Ok(())
    }

    pub async fn set_status(
        &self,
        id: ObjectId,
        status: &str,
        mark_paid: bool,
    ) -> AppResult<()> {
        let mut set = doc! { "status": status, "updatedAt": DateTime::now() };
        if mark_paid {
            set.insert("paidAt", DateTime::now());
        }
        self.collection
            .update_one(doc! { "_id": id }, doc! { "$set": set })
            .await?;
        Ok(())
    }

    pub async fn delete(&self, id: ObjectId) -> AppResult<()> {
        self.collection.delete_one(doc! { "_id": id }).await?;
        Ok(())
    }

    /// Record a processed Stripe event id. Returns false when the
    /// event was already recorded (duplicate delivery) — the unique
    /// index on `eventId` makes the claim atomic.
    pub async fn claim_event(&self, event_id: &str, event_type: &str) -> AppResult<bool> {
        let doc = doc! {
            "eventId": event_id,
            "type": event_type,
            "processedAt": DateTime::now(),
        };
        match self.events.insert_one(doc).await {
            Ok(_) => Ok(true),
            Err(err) => {
                if err.to_string().contains("E11000") {
                    Ok(false)
                } else {
                    Err(err.into())
                }
            }
        }
    }
}
