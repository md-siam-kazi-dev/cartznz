use std::borrow::Cow;

use serde::Deserialize;
use validator::{Validate, ValidationError};

/// Strong-password rule for every NEW password (register, reset,
/// change): at least one lowercase letter, one uppercase letter, one
/// digit, and one special (non-alphanumeric) character. Length 8–128
/// is enforced separately by the `length` validator on each field.
/// The frontend schemas mirror this rule exactly.
fn validate_strong_password(password: &str) -> Result<(), ValidationError> {
    let strong = password.chars().any(|c| c.is_lowercase())
        && password.chars().any(|c| c.is_uppercase())
        && password.chars().any(|c| c.is_ascii_digit())
        && password.chars().any(|c| !c.is_alphanumeric());
    if strong {
        Ok(())
    } else {
        let mut err = ValidationError::new("weak_password");
        err.message = Some(Cow::from(
            "password must include an uppercase letter, a lowercase letter, a number, and a special character",
        ));
        Err(err)
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct RegisterRequest {
    #[validate(length(min = 2, max = 100, message = "name must be 2-100 characters"))]
    pub name: String,
    #[validate(email(message = "a valid email is required"))]
    pub email: String,
    #[validate(length(min = 8, max = 128, message = "password must be at least 8 characters"))]
    #[validate(custom(function = "validate_strong_password"))]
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
    #[validate(custom(function = "validate_strong_password"))]
    pub new_password: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ChangePasswordRequest {
    #[validate(length(min = 1, message = "current password is required"))]
    pub current_password: String,
    #[validate(length(min = 8, max = 128, message = "password must be at least 8 characters"))]
    #[validate(custom(function = "validate_strong_password"))]
    pub new_password: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strong_password_accepts_mixed_passwords() {
        assert!(validate_strong_password("Str0ng!pass").is_ok());
        assert!(validate_strong_password("aB3$xxxx").is_ok());
    }

    #[test]
    fn strong_password_rejects_each_missing_class() {
        assert!(validate_strong_password("str0ng!pass").is_err()); // no uppercase
        assert!(validate_strong_password("STR0NG!PASS").is_err()); // no lowercase
        assert!(validate_strong_password("Strong!pass").is_err()); // no digit
        assert!(validate_strong_password("Str0ngpass").is_err()); // no special
        assert!(validate_strong_password("password").is_err());
    }

    #[test]
    fn register_request_enforces_strength() {
        let weak = RegisterRequest {
            name: "Test User".into(),
            email: "test@example.com".into(),
            password: "password123".into(),
            phone: None,
        };
        assert!(weak.validate().is_err());
        let strong = RegisterRequest {
            password: "Passw0rd!".into(),
            ..weak
        };
        assert!(strong.validate().is_ok());
    }
}
