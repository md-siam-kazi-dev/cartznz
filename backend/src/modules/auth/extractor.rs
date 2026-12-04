use axum::{
    extract::FromRequestParts,
    http::request::Parts,
};
use mongodb::bson::oid::ObjectId;

use crate::{
    common::errors::AppError,
    modules::users::model::ROLE_ADMIN,
    state::AppState,
};

use super::{cookies, jwt};

/// Authenticated caller, extracted from the HttpOnly access cookie.
/// The backend — not Next.js route protection — is the security
/// boundary: every protected handler takes this extractor.
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: ObjectId,
    pub role: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let token = cookies::get_cookie(&parts.headers, cookies::ACCESS_COOKIE)
            .ok_or(AppError::Unauthorized)?;
        let claims = jwt::decode_token(&state.config, &token, jwt::TOKEN_TYPE_ACCESS)?;
        let user_id = ObjectId::parse_str(&claims.sub).map_err(|_| AppError::Unauthorized)?;
        Ok(Self {
            user_id,
            role: claims.role,
        })
    }
}

/// An `AuthUser` that must have the admin role (require_admin guard).
#[derive(Debug, Clone)]
pub struct AdminUser(pub AuthUser);

impl FromRequestParts<AppState> for AdminUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        if user.role != ROLE_ADMIN {
            return Err(AppError::Forbidden);
        }
        Ok(Self(user))
    }
}

