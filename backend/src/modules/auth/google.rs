//! Google sign-in (OAuth 2.0 authorization-code flow).
//!
//! The frontend owns the browser dance (consent redirect + callback on
//! the storefront origin, so the session cookies land where the BFF
//! pattern needs them) and hands the authorization code to
//! POST /auth/google. This module does the two server-side steps that
//! must never happen in a browser:
//!   1. exchange the code for tokens with Google (needs the client
//!      secret), and
//!   2. verify the returned ID token properly — RS256 signature
//!      against Google's published JWKS, plus issuer, audience and
//!      expiry — before trusting the identity claims inside it.

use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::Deserialize;

use crate::common::errors::{AppError, AppResult};

const TOKEN_ENDPOINT: &str = "https://oauth2.googleapis.com/token";
const JWKS_ENDPOINT: &str = "https://www.googleapis.com/oauth2/v3/certs";
const ISSUERS: [&str; 2] = ["https://accounts.google.com", "accounts.google.com"];

/// Identity claims we rely on from a verified Google ID token.
#[derive(Debug, Clone, Deserialize)]
pub struct GoogleClaims {
    pub sub: String,
    pub iss: String,
    pub aud: String,
    pub exp: usize,
    pub email: String,
    #[serde(default)]
    pub email_verified: bool,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    id_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

#[derive(Debug, Deserialize)]
struct Jwk {
    kid: String,
    n: String,
    e: String,
}

/// Exchange an authorization code for Google's token response and
/// return the ID token. Every failure is reported to the caller as a
/// generic "Google sign-in failed" — Google's error details are logged,
/// never leaked.
pub async fn exchange_code(
    client_id: &str,
    client_secret: &str,
    code: &str,
    redirect_uri: &str,
) -> AppResult<String> {
    let http = reqwest::Client::new();
    let response = http
        .post(TOKEN_ENDPOINT)
        .form(&[
            ("code", code),
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("redirect_uri", redirect_uri),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await
        .map_err(|e| {
            tracing::warn!("google token exchange request failed: {e}");
            AppError::ServiceUnavailable("Google sign-in failed".into())
        })?;
    if !response.status().is_success() {
        tracing::warn!(
            "google token exchange rejected with status {}",
            response.status()
        );
        return Err(AppError::Unauthorized);
    }
    let body: TokenResponse = response.json().await.map_err(|e| {
        tracing::warn!("google token exchange returned an unreadable body: {e}");
        AppError::ServiceUnavailable("Google sign-in failed".into())
    })?;
    body.id_token
        .ok_or_else(|| AppError::ServiceUnavailable("Google sign-in failed".into()))
}

/// Pure claim checks, factored out of the network/JWKS work so they can
/// be unit-tested: issuer is Google, audience is *our* client id, the
/// token is unexpired, and Google has verified the email address
/// (an unverified Google email must never become an account key).
pub fn validate_claims(claims: &GoogleClaims, client_id: &str, now_secs: usize) -> AppResult<()> {
    if !ISSUERS.contains(&claims.iss.as_str()) {
        return Err(AppError::Unauthorized);
    }
    if claims.aud != client_id {
        return Err(AppError::Unauthorized);
    }
    if claims.exp <= now_secs {
        return Err(AppError::Unauthorized);
    }
    if !claims.email_verified {
        return Err(AppError::Unauthorized);
    }
    Ok(())
}

/// Verify an ID token's RS256 signature against Google's JWKS and
/// validate its claims. The `jsonwebtoken` decode re-checks signature,
/// expiry, issuer and audience; `validate_claims` then applies the
/// same rules (plus email_verified) explicitly.
pub async fn verify_id_token(id_token: &str, client_id: &str) -> AppResult<GoogleClaims> {
    let header = decode_header(id_token).map_err(|_| AppError::Unauthorized)?;
    let kid = header.kid.ok_or(AppError::Unauthorized)?;

    let http = reqwest::Client::new();
    let jwks: Jwks = http
        .get(JWKS_ENDPOINT)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| {
            tracing::warn!("fetching google JWKS failed: {e}");
            AppError::ServiceUnavailable("Google sign-in failed".into())
        })?
        .json()
        .await
        .map_err(|e| {
            tracing::warn!("google JWKS response was unreadable: {e}");
            AppError::ServiceUnavailable("Google sign-in failed".into())
        })?;
    let jwk = jwks
        .keys
        .iter()
        .find(|k| k.kid == kid)
        .ok_or(AppError::Unauthorized)?;
    let key = DecodingKey::from_rsa_components(&jwk.n, &jwk.e)
        .map_err(|_| AppError::Unauthorized)?;

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_issuer(&ISSUERS);
    validation.set_audience(&[client_id]);

    let data = decode::<GoogleClaims>(id_token, &key, &validation)
        .map_err(|_| AppError::Unauthorized)?;
    let now_secs = chrono::Utc::now().timestamp().max(0) as usize;
    validate_claims(&data.claims, client_id, now_secs)?;
    Ok(data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLIENT_ID: &str = "test-client-id.apps.googleusercontent.com";
    const NOW: usize = 1_700_000_000;

    fn claims() -> GoogleClaims {
        GoogleClaims {
            sub: "1234567890".to_string(),
            iss: "https://accounts.google.com".to_string(),
            aud: CLIENT_ID.to_string(),
            exp: NOW + 3600,
            email: "person@example.com".to_string(),
            email_verified: true,
            name: Some("Test Person".to_string()),
        }
    }

    #[test]
    fn valid_claims_pass() {
        assert!(validate_claims(&claims(), CLIENT_ID, NOW).is_ok());
    }

    #[test]
    fn bare_issuer_domain_also_passes() {
        let mut c = claims();
        c.iss = "accounts.google.com".to_string();
        assert!(validate_claims(&c, CLIENT_ID, NOW).is_ok());
    }

    #[test]
    fn wrong_issuer_is_rejected() {
        let mut c = claims();
        c.iss = "https://evil.example.com".to_string();
        assert!(validate_claims(&c, CLIENT_ID, NOW).is_err());
    }

    #[test]
    fn wrong_audience_is_rejected() {
        let mut c = claims();
        c.aud = "someone-elses-client-id".to_string();
        assert!(validate_claims(&c, CLIENT_ID, NOW).is_err());
    }

    #[test]
    fn expired_token_is_rejected() {
        let mut c = claims();
        c.exp = NOW;
        assert!(validate_claims(&c, CLIENT_ID, NOW).is_err());
    }

    #[test]
    fn unverified_email_is_rejected() {
        let mut c = claims();
        c.email_verified = false;
        assert!(validate_claims(&c, CLIENT_ID, NOW).is_err());
    }
}
