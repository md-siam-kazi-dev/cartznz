use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Algorithm, Argon2, Params, Version,
};

use crate::{common::errors::AppError, config::AppConfig};

fn argon2(config: &AppConfig) -> Result<Argon2<'_>, AppError> {
    let params = Params::new(
        config.argon2_memory_cost,
        config.argon2_iterations,
        config.argon2_parallelism,
        None,
    )
    .map_err(|e| AppError::Internal(format!("invalid Argon2 params: {e}")))?;
    Ok(Argon2::new(Algorithm::Argon2id, Version::V0x13, params))
}

/// Hash a password with Argon2id using the env-configured parameters
/// (ARGON2_MEMORY_COST / ARGON2_ITERATIONS / ARGON2_PARALLELISM).
pub fn hash_password(config: &AppConfig, password: &str) -> Result<String, AppError> {
    // Salt from a v4 UUID's random bytes (122 bits of entropy from the
    // OS RNG via uuid's getrandom backend).
    let salt_bytes = uuid::Uuid::new_v4().into_bytes();
    let salt = SaltString::encode_b64(&salt_bytes)
        .map_err(|e| AppError::Internal(format!("salt generation failed: {e}")))?;
    argon2(config)?
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| AppError::Internal(format!("password hashing failed: {e}")))
}

pub fn verify_password(config: &AppConfig, password: &str, stored_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored_hash) else {
        return false;
    };
    argon2(config)
        .map(|a| a.verify_password(password.as_bytes(), &parsed).is_ok())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> AppConfig {
        AppConfig {
            app_env: "test".into(),
            server_host: "127.0.0.1".into(),
            server_port: 8080,
            mongodb_uri: "mongodb://localhost:27017".into(),
            mongodb_uri_explicit: false,
            mongodb_database: "cartznz_test".into(),
            jwt_access_secret: "test-access".into(),
            jwt_refresh_secret: "test-refresh".into(),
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
    fn hash_and_verify_roundtrip() {
        let config = test_config();
        let hash = hash_password(&config, "correct horse battery staple").unwrap();
        assert!(hash.starts_with("$argon2id$"));
        assert!(verify_password(&config, "correct horse battery staple", &hash));
        assert!(!verify_password(&config, "wrong password", &hash));
    }

    #[test]
    fn hashes_are_salted() {
        let config = test_config();
        let a = hash_password(&config, "same-password").unwrap();
        let b = hash_password(&config, "same-password").unwrap();
        assert_ne!(a, b);
    }
}
