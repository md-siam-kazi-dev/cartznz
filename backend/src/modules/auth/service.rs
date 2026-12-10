use mongodb::bson::{oid::ObjectId, DateTime};
use uuid::Uuid;
use validator::Validate;

use crate::{
    common::errors::{AppError, AppResult},
    config::AppConfig,
    modules::users::{
        dto::UserResponse,
        model::{normalize_email, User},
        repository::UserRepository,
    },
};

use super::{
    dto::*,
    google,
    jwt,
    mailer::{DevLogMailer, PasswordResetMailer},
    model::{PasswordResetToken, RefreshToken},
    password::{hash_password, verify_password},
    repository::AuthRepository,
    tokens::{generate_opaque_token, hash_token},
};

/// Tokens issued for one session, plus the user they belong to.
pub struct IssuedSession {
    pub user: UserResponse,
    pub access_token: String,
    pub refresh_token: String,
}

#[derive(Clone)]
pub struct AuthService {
    config: std::sync::Arc<AppConfig>,
    users: UserRepository,
    auth_repo: AuthRepository,
    mailer: std::sync::Arc<dyn PasswordResetMailer>,
}

/// What presenting a refresh token means, given its record and (when it
/// was already rotated) the record of its replacement.
#[derive(Debug, PartialEq, Eq)]
enum RefreshDecision {
    /// Fresh token: rotate it and issue the next session.
    Rotate,
    /// Already rotated, but the replacement was never used: a parallel
    /// refresh, or a rotation whose cookie never reached the browser.
    /// Issue a sibling session in the same family.
    Leeway,
    /// Already rotated and the replacement has been used or revoked:
    /// two parties hold tokens from this login. Revoke the family.
    Theft,
    /// Revoked without rotation (logout, password change). Revoke the
    /// family and refuse.
    Revoked,
}

fn refresh_decision(
    record: &RefreshToken,
    replacement: Option<&RefreshToken>,
) -> RefreshDecision {
    if record.replaced_by_token_id.is_some() {
        return match replacement {
            // Replacement still unused (or already cleaned up): the
            // client plausibly never received it.
            None => RefreshDecision::Leeway,
            Some(r) if r.replaced_by_token_id.is_none() && r.revoked_at.is_none() => {
                RefreshDecision::Leeway
            }
            Some(_) => RefreshDecision::Theft,
        };
    }
    if record.revoked_at.is_some() {
        return RefreshDecision::Revoked;
    }
    RefreshDecision::Rotate
}

impl AuthService {
    pub fn new(db: &mongodb::Database, config: std::sync::Arc<AppConfig>) -> Self {
        let mailer = DevLogMailer {
            frontend_url: config.frontend_url.clone(),
            is_production: config.is_production(),
        };
        Self {
            users: UserRepository::new(db),
            auth_repo: AuthRepository::new(db),
            mailer: std::sync::Arc::new(mailer),
            config,
        }
    }

    fn validate<T: Validate>(input: &T) -> AppResult<()> {
        input
            .validate()
            .map_err(|e| AppError::Validation(e.to_string()))
    }

    async fn issue_session(
        &self,
        user: &User,
        family_id: String,
        user_agent: Option<String>,
        ip_address: Option<String>,
    ) -> AppResult<IssuedSession> {
        let user_id = user.id.ok_or_else(|| AppError::Internal("user has no id".into()))?;
        let user_id_hex = user_id.to_hex();
        let access_token = jwt::create_access_token(&self.config, &user_id_hex, &user.role)?;
        let (refresh_token, _jti) = jwt::create_refresh_token(&self.config, &user_id_hex, &user.role)?;

        let expires_at = DateTime::from_millis(
            chrono::Utc::now().timestamp_millis()
                + (self.config.refresh_token_expiry as i64) * 1000,
        );
        self.auth_repo
            .insert_refresh_token(&RefreshToken {
                id: None,
                user_id,
                token_hash: hash_token(&refresh_token),
                family_id,
                expires_at,
                revoked_at: None,
                replaced_by_token_id: None,
                user_agent,
                ip_address,
                created_at: DateTime::now(),
            })
            .await?;

        Ok(IssuedSession {
            user: UserResponse::from(user),
            access_token,
            refresh_token,
        })
    }

    // ---- register / login / logout ----

    pub async fn register(
        &self,
        input: RegisterRequest,
        user_agent: Option<String>,
        ip_address: Option<String>,
    ) -> AppResult<IssuedSession> {
        Self::validate(&input)?;
        let email = normalize_email(&input.email);
        if self.users.find_by_email(&email).await?.is_some() {
            return Err(AppError::Conflict("an account with this email already exists".into()));
        }
        let password_hash = hash_password(&self.config, &input.password)?;
        let phone = input.phone.and_then(|p| {
            let trimmed = p.trim().to_string();
            if trimmed.is_empty() { None } else { Some(trimmed) }
        });
        let mut user = User::new_customer(input.name.trim().to_string(), email, phone, password_hash);
        let id = self.users.insert(&user).await?;
        user.id = Some(id);
        self.issue_session(&user, Uuid::new_v4().to_string(), user_agent, ip_address)
            .await
    }

    /// Returns the session on success. Credential failures are always the
    /// generic `Unauthorized` so callers cannot enumerate accounts;
    /// blocked accounts get `Forbidden`.
    pub async fn login(
        &self,
        input: LoginRequest,
        user_agent: Option<String>,
        ip_address: Option<String>,
    ) -> AppResult<IssuedSession> {
        Self::validate(&input)?;
        let email = normalize_email(&input.email);
        let user = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or(AppError::Unauthorized)?;
        if !verify_password(&self.config, &input.password, &user.password_hash) {
            return Err(AppError::Unauthorized);
        }
        if !user.is_active {
            return Err(AppError::Forbidden);
        }
        if let Some(id) = user.id {
            let _ = self.users.touch_last_login(id).await;
        }
        self.issue_session(&user, Uuid::new_v4().to_string(), user_agent, ip_address)
            .await
    }

    /// Google sign-in: exchange the authorization code, verify the ID
    /// token, then find-or-create the account and issue a session
    /// exactly like password login. A Google identity whose email
    /// matches an existing account signs into that account; blocked
    /// accounts get `Forbidden`, mirroring login.
    pub async fn google_login(
        &self,
        input: GoogleLoginRequest,
        user_agent: Option<String>,
        ip_address: Option<String>,
    ) -> AppResult<IssuedSession> {
        Self::validate(&input)?;
        let (client_id, client_secret) = match (
            &self.config.google_client_id,
            &self.config.google_client_secret,
        ) {
            (Some(id), Some(secret)) => (id.clone(), secret.clone()),
            _ => {
                return Err(AppError::GoogleAuthNotConfigured(
                    "set GOOGLE_CLIENT_ID and GOOGLE_CLIENT_SECRET to enable Google sign-in"
                        .into(),
                ))
            }
        };

        let id_token = google::exchange_code(
            &client_id,
            &client_secret,
            &input.code,
            &input.redirect_uri,
        )
        .await?;
        let claims = google::verify_id_token(&id_token, &client_id).await?;
        let email = normalize_email(&claims.email);

        let user = match self.users.find_by_email(&email).await? {
            Some(existing) => {
                if !existing.is_active {
                    return Err(AppError::Forbidden);
                }
                existing
            }
            None => {
                // No usable password: store a hash of a random opaque
                // token nobody knows. The user can set a real password
                // later through the forgot-password flow.
                let name = claims
                    .name
                    .as_deref()
                    .map(str::trim)
                    .filter(|n| !n.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| {
                        email
                            .split('@')
                            .next()
                            .filter(|s| !s.is_empty())
                            .unwrap_or("Customer")
                            .to_string()
                    });
                let password_hash =
                    hash_password(&self.config, &generate_opaque_token())?;
                let mut created = User::new_customer(name, email, None, password_hash);
                // Google has already verified this email address.
                created.is_email_verified = true;
                let id = self.users.insert(&created).await?;
                created.id = Some(id);
                created
            }
        };
        if let Some(id) = user.id {
            let _ = self.users.touch_last_login(id).await;
        }
        self.issue_session(&user, Uuid::new_v4().to_string(), user_agent, ip_address)
            .await
    }

    pub async fn logout(&self, refresh_token: Option<&str>) -> AppResult<()> {
        if let Some(token) = refresh_token {
            if let Some(record) = self
                .auth_repo
                .find_refresh_by_hash(&hash_token(token))
                .await?
            {
                if let Some(id) = record.id {
                    self.auth_repo.revoke_refresh_token(id).await?;
                }
            }
        }
        Ok(())
    }

    // ---- refresh with rotation + reuse detection ----

    pub async fn refresh(
        &self,
        refresh_token: &str,
        user_agent: Option<String>,
        ip_address: Option<String>,
    ) -> AppResult<IssuedSession> {
        let claims = jwt::decode_token(&self.config, refresh_token, jwt::TOKEN_TYPE_REFRESH)?;
        let record = self
            .auth_repo
            .find_refresh_by_hash(&hash_token(refresh_token))
            .await?
            .ok_or(AppError::Unauthorized)?;

        // Reuse detection with leeway for legitimate replays. A rotated
        // token can legitimately be presented again when two requests
        // refresh in parallel (both hold the same cookie; the second
        // arrives after rotation) or when the rotation happened during
        // a Server Component render, where the frontend cannot write
        // the new cookie back to the browser. In both cases the
        // replacement token has never been used. Only when the
        // replacement has itself been rotated or revoked do two
        // parties hold live tokens — that is theft, and the whole
        // family is revoked.
        let replacement = match record.replaced_by_token_id {
            Some(id) => self.auth_repo.find_refresh_by_id(id).await?,
            None => None,
        };
        let decision = refresh_decision(&record, replacement.as_ref());
        if matches!(decision, RefreshDecision::Theft | RefreshDecision::Revoked) {
            tracing::warn!(
                "refresh token reuse detected for family {}; revoking family",
                record.family_id
            );
            self.auth_repo.revoke_family(&record.family_id).await?;
            return Err(AppError::Unauthorized);
        }
        if record.expires_at < DateTime::now() {
            return Err(AppError::Unauthorized);
        }

        let user_id = ObjectId::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;
        if record.user_id != user_id {
            return Err(AppError::Unauthorized);
        }
        let user = self
            .users
            .find_by_id(user_id)
            .await?
            .ok_or(AppError::Unauthorized)?;
        if !user.is_active {
            return Err(AppError::Forbidden);
        }

        // Rotate: issue the new session in the same family first so we
        // know the replacement id, then mark the old token rotated.
        let old_id = record.id.ok_or(AppError::Unauthorized)?;
        let session = self
            .issue_session(&user, record.family_id.clone(), user_agent, ip_address)
            .await?;
        let new_record = self
            .auth_repo
            .find_refresh_by_hash(&hash_token(&session.refresh_token))
            .await?
            .ok_or(AppError::Internal("new refresh record missing".into()))?;
        // In the leeway path the presented token is already marked
        // rotated; leave its replacement pointer untouched so a later
        // replay is judged against the same replacement.
        if decision == RefreshDecision::Rotate {
            if let Some(new_id) = new_record.id {
                self.auth_repo.mark_rotated(old_id, new_id).await?;
            }
        }
        Ok(session)
    }

    // ---- password reset ----

    /// Always succeeds from the caller's point of view, whether or not
    /// the email exists (no account enumeration).
    pub async fn forgot_password(&self, input: ForgotPasswordRequest) -> AppResult<()> {
        Self::validate(&input)?;
        let email = normalize_email(&input.email);
        if let Some(user) = self.users.find_by_email(&email).await? {
            if let Some(user_id) = user.id {
                self.auth_repo.invalidate_resets_for_user(user_id).await?;
                let token = generate_opaque_token();
                let expires_at = DateTime::from_millis(
                    chrono::Utc::now().timestamp_millis()
                        + (self.config.password_reset_expiry as i64) * 1000,
                );
                self.auth_repo
                    .insert_reset_token(&PasswordResetToken {
                        id: None,
                        user_id,
                        token_hash: hash_token(&token),
                        expires_at,
                        used_at: None,
                        created_at: DateTime::now(),
                    })
                    .await?;
                self.mailer.send_password_reset(&user.email, &token);
            }
        }
        Ok(())
    }

    pub async fn reset_password(&self, input: ResetPasswordRequest) -> AppResult<()> {
        Self::validate(&input)?;
        let record = self
            .auth_repo
            .find_reset_by_hash(&hash_token(&input.token))
            .await?
            .ok_or(AppError::Validation("invalid or expired reset token".into()))?;
        if record.used_at.is_some() || record.expires_at < DateTime::now() {
            return Err(AppError::Validation("invalid or expired reset token".into()));
        }
        let record_id = record.id.ok_or(AppError::Internal("reset record has no id".into()))?;
        let new_hash = hash_password(&self.config, &input.new_password)?;
        self.users.update_password(record.user_id, &new_hash).await?;
        self.auth_repo.mark_reset_used(record_id).await?;
        // A reset ends every existing session for the account.
        self.auth_repo.revoke_all_for_user(record.user_id).await?;
        Ok(())
    }

    pub async fn change_password(
        &self,
        user_id: ObjectId,
        current_refresh_token: Option<&str>,
        input: ChangePasswordRequest,
    ) -> AppResult<()> {
        Self::validate(&input)?;
        let user = self
            .users
            .find_by_id(user_id)
            .await?
            .ok_or(AppError::NotFound("user not found".into()))?;
        if !verify_password(&self.config, &input.current_password, &user.password_hash) {
            return Err(AppError::Validation("current password is incorrect".into()));
        }
        // Keep the caller's own session (identified by the refresh
        // cookie they presented, if any); revoke every other session.
        let current_id = match current_refresh_token {
            Some(token) => self
                .auth_repo
                .find_refresh_by_hash(&hash_token(token))
                .await?
                .and_then(|r| r.id),
            None => None,
        };
        let new_hash = hash_password(&self.config, &input.new_password)?;
        self.users.update_password(user_id, &new_hash).await?;
        self.auth_repo
            .revoke_all_for_user_except(user_id, current_id)
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(replaced_by: Option<ObjectId>, revoked: bool) -> RefreshToken {
        RefreshToken {
            id: Some(ObjectId::new()),
            user_id: ObjectId::new(),
            token_hash: "hash".into(),
            family_id: "family".into(),
            expires_at: DateTime::now(),
            revoked_at: revoked.then(DateTime::now),
            replaced_by_token_id: replaced_by,
            user_agent: None,
            ip_address: None,
            created_at: DateTime::now(),
        }
    }

    #[test]
    fn fresh_token_rotates() {
        assert_eq!(
            refresh_decision(&token(None, false), None),
            RefreshDecision::Rotate
        );
    }

    #[test]
    fn rotated_with_unused_replacement_gets_leeway() {
        // Parallel refresh / lost rotation cookie: the replacement was
        // issued but never presented.
        let replacement = token(None, false);
        let presented = token(replacement.id, true);
        assert_eq!(
            refresh_decision(&presented, Some(&replacement)),
            RefreshDecision::Leeway
        );
    }

    #[test]
    fn rotated_with_missing_replacement_gets_leeway() {
        let presented = token(Some(ObjectId::new()), true);
        assert_eq!(
            refresh_decision(&presented, None),
            RefreshDecision::Leeway
        );
    }

    #[test]
    fn rotated_with_used_replacement_is_theft() {
        // The chain advanced past the replacement, yet the old token
        // reappeared: two parties hold tokens from this login.
        let replacement = token(Some(ObjectId::new()), true);
        let presented = token(replacement.id, true);
        assert_eq!(
            refresh_decision(&presented, Some(&replacement)),
            RefreshDecision::Theft
        );
    }

    #[test]
    fn rotated_with_revoked_replacement_is_theft() {
        // E.g. logout revoked the replacement; replaying its
        // predecessor must not resurrect the session.
        let replacement = token(None, true);
        let presented = token(replacement.id, true);
        assert_eq!(
            refresh_decision(&presented, Some(&replacement)),
            RefreshDecision::Theft
        );
    }

    #[test]
    fn revoked_without_rotation_is_refused() {
        assert_eq!(
            refresh_decision(&token(None, true), None),
            RefreshDecision::Revoked
        );
    }
}
