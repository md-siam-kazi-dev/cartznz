use mongodb::bson::{doc, oid::ObjectId, DateTime, Document};
use serde::{Deserialize, Serialize};

/// Audit log entry — DATABASE.md section 17. Records important
/// administrator actions (order status changes, refunds, customer
/// blocking, coupon changes, review moderation, inventory
/// adjustments). Never stores passwords, tokens, or payment secrets.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuditLog {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub actor_id: ObjectId,
    /// Dotted action name, e.g. `order.status_changed`.
    pub action: String,
    /// Entity kind, e.g. `order`, `user`, `coupon`, `review`, `product`.
    pub entity_type: String,
    /// Entity identifier as a string (ObjectId hex for documents, the
    /// coupon code for coupons) so one field serves every entity kind.
    pub entity_id: String,
    #[serde(default)]
    pub changes: Document,
    pub created_at: DateTime,
}

impl AuditLog {
    pub fn new(
        actor_id: ObjectId,
        action: &str,
        entity_type: &str,
        entity_id: String,
        changes: Document,
    ) -> Self {
        Self {
            id: None,
            actor_id,
            action: action.to_string(),
            entity_type: entity_type.to_string(),
            entity_id,
            changes,
            created_at: DateTime::now(),
        }
    }
}

/// Convenience builder for a simple old/new change document.
pub fn change_doc(pairs: &[(&str, mongodb::bson::Bson, mongodb::bson::Bson)]) -> Document {
    let mut changes = doc! {};
    for (field, old, new) in pairs {
        changes.insert(*field, doc! { "old": old.clone(), "new": new.clone() });
    }
    changes
}
