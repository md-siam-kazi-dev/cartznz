use serde::Deserialize;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(length(min = 2, max = 100, message = "name must be 2-100 characters"))]
    pub name: String,
    #[validate(email(message = "a valid email is required"))]
    pub email: String,
    #[validate(length(min = 8, max = 128, message = "password must be at least 8 characters"))]
    pub password: String,
    /// Optional, international format (e.g. +14155552671).
    #[validate(length(max = 32))]
    #[serde(default)]
    pub phone: Option<String>,
    // NOTE: no `role` field — public registration always creates a
    // customer. Any role sent by the client is ignored by serde.
}

#[derive(Debug, Deserialize, Validate)]
pub struct LoginRequest {
    #[validate(email(message = "a valid email is required"))]
    pub email: String,
    #[validate(length(min = 1, message = "password is required"))]
    pub password: String,
}

/// Google sign-in: the frontend's OAuth callback hands us the
/// authorization `code` plus the exact `redirect_uri` it was issued
/// for (Google requires it to be repeated verbatim at exchange time).
#[derive(Debug, Deserialize, Validate)]
pub struct GoogleLoginRequest {
    #[validate(length(min = 1, message = "an authorization code is required"))]
    pub code: String,
    #[validate(length(min = 1, message = "a redirect URI is required"))]
    pub redirect_uri: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ForgotPasswordRequest {
    #[validate(email(message = "a valid email is required"))]
    pub email: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ResetPasswordRequest {
    #[validate(length(min = 16, message = "a valid reset token is required"))]
    pub token: String,
    #[validate(length(min = 8, max = 128, message = "password must be at least 8 characters"))]
    pub new_password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ChangePasswordRequest {
    #[validate(length(min = 1, message = "current password is required"))]
    pub current_password: String,
    #[validate(length(min = 8, max = 128, message = "password must be at least 8 characters"))]
    pub new_password: String,
}
