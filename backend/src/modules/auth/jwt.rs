use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{common::errors::AppError, config::AppConfig};

pub const ISSUER: &str = "cartznz-api";
pub const AUDIENCE: &str = "cartznz-frontend";
pub const TOKEN_TYPE_ACCESS: &str = "access";
pub const TOKEN_TYPE_REFRESH: &str = "refresh";

/// JWT claims — ARCHITECTURE.md section 6.3.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Claims {
    pub sub: String,
    pub role: String,
    pub iss: String,
    pub aud: String,
    pub iat: usize,
    pub exp: usize,
    pub jti: String,
    pub token_type: String,
}

fn now_secs() -> usize {
    chrono::Utc::now().timestamp().max(0) as usize
}

fn encode_claims(claims: &Claims, secret: &str) -> Result<String, AppError> {
    encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(format!("token signing failed: {e}")))
}

fn build_claims(user_id: &str, role: &str, token_type: &str, ttl_secs: u64, jti: String) -> Claims {
    let now = now_secs();
    Claims {
        sub: user_id.to_string(),
        role: role.to_string(),
        iss: ISSUER.to_string(),
        aud: AUDIENCE.to_string(),
        iat: now,
        exp: now + ttl_secs as usize,
        jti,
        token_type: token_type.to_string(),
    }
}

/// Create a signed access token (JWT_ACCESS_SECRET, ACCESS_TOKEN_EXPIRY).
pub fn create_access_token(config: &AppConfig, user_id: &str, role: &str) -> Result<String, AppError> {
    let claims = build_claims(user_id, role, TOKEN_TYPE_ACCESS, config.access_token_expiry, Uuid::new_v4().to_string());
    encode_claims(&claims, &config.jwt_access_secret)
}

/// Create a signed refresh token (JWT_REFRESH_SECRET, REFRESH_TOKEN_EXPIRY).
/// Returns the token and its `jti`, which identifies the stored record.
pub fn create_refresh_token(config: &AppConfig, user_id: &str, role: &str) -> Result<(String, String), AppError> {
    let jti = Uuid::new_v4().to_string();
    let claims = build_claims(user_id, role, TOKEN_TYPE_REFRESH, config.refresh_token_expiry, jti.clone());
    let token = encode_claims(&claims, &config.jwt_refresh_secret)?;
    Ok((token, jti))
}

fn validation() -> Validation {
    let mut validation = Validation::default();
    validation.set_issuer(&[ISSUER]);
    validation.set_audience(&[AUDIENCE]);
    validation.leeway = 0;
    validation
}

/// Decode and fully validate a token: signature, issuer, audience,
/// expiry, and that `token_type` matches the expected kind.
pub fn decode_token(config: &AppConfig, token: &str, expected_type: &str) -> Result<Claims, AppError> {
    let secret = if expected_type == TOKEN_TYPE_ACCESS {
        &config.jwt_access_secret
    } else {
        &config.jwt_refresh_secret
    };
    let data = decode::<Claims>(token, &DecodingKey::from_secret(secret.as_bytes()), &validation())
        .map_err(|_| AppError::Unauthorized)?;
    if data.claims.token_type != expected_type {
        return Err(AppError::Unauthorized);
    }
    Ok(data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn test_config() -> AppConfig {
        AppConfig {
            app_env: "test".into(),
            server_host: "127.0.0.1".into(),
            server_port: 8080,
            mongodb_uri: "mongodb://localhost:27017".into(),
            mongodb_uri_explicit: false,
            mongodb_database: "cartznz_test".into(),
            jwt_access_secret: "test-access-secret".into(),
            jwt_refresh_secret: "test-refresh-secret".into(),
            access_token_expiry: 900,
            refresh_token_expiry: 604_800,
            frontend_url: "http://localhost:3000".into(),
            trusted_proxies: crate::common::client_ip::TrustedProxies::default(),
            cookie_secure: false,
            cookie_same_site: "lax".into(),
            hsts_enabled: false,
            argon2_memory_cost: 19456,
            argon2_iterations: 2,
            argon2_parallelism: 1,
            password_reset_expiry: 3600,
            cloudinary_cloud_name: None,
            cloudinary_api_key: None,
            cloudinary_api_secret: None,
            stripe_secret_key: None,
            stripe_webhook_secret: None,
            google_client_id: None,
            google_client_secret: None,
            imgbb_api_key: None,
        automation_api_key: None,
            shipping_flat_rate_cents: 999,
            free_shipping_threshold_cents: 7500,
        }
    }

    #[test]
    fn access_token_roundtrip() {
        let config = test_config();
        let token = create_access_token(&config, "665f1c2a8a1b4e5d6f7a1234", "customer").unwrap();
        let claims = decode_token(&config, &token, TOKEN_TYPE_ACCESS).unwrap();
        assert_eq!(claims.sub, "665f1c2a8a1b4e5d6f7a1234");
        assert_eq!(claims.role, "customer");
        assert_eq!(claims.iss, ISSUER);
        assert_eq!(claims.aud, AUDIENCE);
        assert_eq!(claims.token_type, TOKEN_TYPE_ACCESS);
        assert!(claims.exp > claims.iat);
    }

    #[test]
    fn refresh_token_roundtrip() {
        let config = test_config();
        let (token, jti) = create_refresh_token(&config, "user-1", "admin").unwrap();
        let claims = decode_token(&config, &token, TOKEN_TYPE_REFRESH).unwrap();
        assert_eq!(claims.jti, jti);
        assert_eq!(claims.token_type, TOKEN_TYPE_REFRESH);
    }

    #[test]
    fn wrong_token_type_is_rejected() {
        let config = test_config();
        // An access token must not be usable as a refresh token and vice versa.
        let access = create_access_token(&config, "user-1", "customer").unwrap();
        assert!(decode_token(&config, &access, TOKEN_TYPE_REFRESH).is_err());
        let (refresh, _) = create_refresh_token(&config, "user-1", "customer").unwrap();
        assert!(decode_token(&config, &refresh, TOKEN_TYPE_ACCESS).is_err());
    }

    #[test]
    fn expired_token_is_rejected() {
        let config = test_config();
        let now = now_secs();
        let claims = Claims {
            sub: "user-1".into(),
            role: "customer".into(),
            iss: ISSUER.into(),
            aud: AUDIENCE.into(),
            iat: now - 7200,
            exp: now - 3600,
            jti: Uuid::new_v4().to_string(),
            token_type: TOKEN_TYPE_ACCESS.into(),
        };
        let token = encode_claims(&claims, &config.jwt_access_secret).unwrap();
        assert!(decode_token(&config, &token, TOKEN_TYPE_ACCESS).is_err());
    }

    #[test]
    fn tampered_or_wrong_secret_is_rejected() {
        let config = test_config();
        let claims = build_claims("user-1", "customer", TOKEN_TYPE_ACCESS, 900, Uuid::new_v4().to_string());
        let forged = encode_claims(&claims, "attacker-secret").unwrap();
        assert!(decode_token(&config, &forged, TOKEN_TYPE_ACCESS).is_err());
    }
}
