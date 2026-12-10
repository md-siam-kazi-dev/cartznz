use mongodb::{
    bson::{doc, oid::ObjectId, DateTime},
    Collection,
};

use crate::common::errors::AppResult;

use super::model::{PasswordResetToken, RefreshToken};

#[derive(Clone)]
pub struct AuthRepository {
    refresh_tokens: Collection<RefreshToken>,
    reset_tokens: Collection<PasswordResetToken>,
}

impl AuthRepository {
    pub fn new(db: &mongodb::Database) -> Self {
        Self {
            refresh_tokens: db.collection::<RefreshToken>("refresh_tokens"),
            reset_tokens: db.collection::<PasswordResetToken>("password_reset_tokens"),
        }
    }

    // ---- refresh tokens ----

    pub async fn insert_refresh_token(&self, token: &RefreshToken) -> AppResult<ObjectId> {
        let result = self.refresh_tokens.insert_one(token).await?;
        result
            .inserted_id
            .as_object_id()
            .ok_or_else(|| crate::common::errors::AppError::Internal("missing inserted id".into()))
    }

    pub async fn find_refresh_by_hash(&self, token_hash: &str) -> AppResult<Option<RefreshToken>> {
        Ok(self
            .refresh_tokens
            .find_one(doc! { "tokenHash": token_hash })
            .await?)
    }

    pub async fn find_refresh_by_id(&self, id: ObjectId) -> AppResult<Option<RefreshToken>> {
        Ok(self.refresh_tokens.find_one(doc! { "_id": id }).await?)
    }

    /// Mark a token rotated: it has been replaced by `replacement_id`.
    pub async fn mark_rotated(&self, id: ObjectId, replacement_id: ObjectId) -> AppResult<()> {
        self.refresh_tokens
            .update_one(
                doc! { "_id": id },
                doc! { "$set": {
                    "replacedByTokenId": replacement_id,
                    "revokedAt": DateTime::now(),
                } },
            )
            .await?;
        Ok(())
    }

    pub async fn revoke_refresh_token(&self, id: ObjectId) -> AppResult<()> {
        self.refresh_tokens
            .update_one(
                doc! { "_id": id, "revokedAt": { "$exists": false } },
                doc! { "$set": { "revokedAt": DateTime::now() } },
            )
            .await?;
        Ok(())
    }

    /// Revoke every still-valid token in a family (reuse response).
    pub async fn revoke_family(&self, family_id: &str) -> AppResult<()> {
        self.refresh_tokens
            .update_many(
                doc! { "familyId": family_id, "revokedAt": { "$exists": false } },
                doc! { "$set": { "revokedAt": DateTime::now() } },
            )
            .await?;
        Ok(())
    }

    /// Revoke all of a user's sessions (logout everywhere, password
    /// reset/change).
    pub async fn revoke_all_for_user(&self, user_id: ObjectId) -> AppResult<()> {
        self.refresh_tokens
            .update_many(
                doc! { "userId": user_id, "revokedAt": { "$exists": false } },
                doc! { "$set": { "revokedAt": DateTime::now() } },
            )
            .await?;
        Ok(())
    }

    /// Revoke all of a user's sessions except one record (used by
    /// change-password to keep the caller's own session alive).
    pub async fn revoke_all_for_user_except(
        &self,
        user_id: ObjectId,
        except: Option<ObjectId>,
    ) -> AppResult<()> {
        let mut filter = doc! {
            "userId": user_id,
            "revokedAt": { "$exists": false },
        };
        if let Some(except_id) = except {
            filter.insert("_id", doc! { "$ne": except_id });
        }
        self.refresh_tokens
            .update_many(
                filter,
                doc! { "$set": { "revokedAt": DateTime::now() } },
            )
            .await?;
        Ok(())
    }

    // ---- password reset tokens ----

    pub async fn insert_reset_token(&self, token: &PasswordResetToken) -> AppResult<()> {
        self.reset_tokens.insert_one(token).await?;
        Ok(())
    }

    pub async fn find_reset_by_hash(&self, token_hash: &str) -> AppResult<Option<PasswordResetToken>> {
        Ok(self
            .reset_tokens
            .find_one(doc! { "tokenHash": token_hash })
            .await?)
    }

    pub async fn mark_reset_used(&self, id: ObjectId) -> AppResult<()> {
        self.reset_tokens
            .update_one(
                doc! { "_id": id },
                doc! { "$set": { "usedAt": DateTime::now() } },
            )
            .await?;
        Ok(())
    }

    /// Invalidate any outstanding reset tokens for a user (called when a
    /// new one is issued or the password changes).
    pub async fn invalidate_resets_for_user(&self, user_id: ObjectId) -> AppResult<()> {
        self.reset_tokens
            .update_many(
                doc! { "userId": user_id, "usedAt": { "$exists": false } },
                doc! { "$set": { "usedAt": DateTime::now() } },
            )
            .await?;
        Ok(())
    }
}
