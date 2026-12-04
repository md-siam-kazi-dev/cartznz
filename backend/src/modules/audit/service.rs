use mongodb::{bson::Document, Collection};

use super::model::AuditLog;

/// Append-only audit writer (DATABASE.md section 17). Recording an
/// audit entry must never fail the admin operation that triggered it:
/// failures are logged and swallowed.
#[derive(Clone)]
pub struct AuditService {
    collection: Collection<AuditLog>,
}

impl AuditService {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            collection: db.collection::<AuditLog>("audit_logs"),
        }
    }

    pub async fn record(
        &self,
        actor_id: mongodb::bson::oid::ObjectId,
        action: &str,
        entity_type: &str,
        entity_id: String,
        changes: Document,
    ) {
        let entry = AuditLog::new(actor_id, action, entity_type, entity_id, changes);
        if let Err(err) = self.collection.insert_one(&entry).await {
            tracing::error!("failed to write audit log entry ({action}): {err}");
        }
    }
}
