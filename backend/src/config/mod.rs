use anyhow::{bail, Context};

/// Application configuration loaded from environment variables.
/// See ARCHITECTURE.md section 17.2 and backend/.env.example.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_env: String,
    pub server_host: String,
    pub server_port: u16,
    pub mongodb_uri: String,
    pub mongodb_database: String,
    pub jwt_access_secret: String,
    pub jwt_refresh_secret: String,
    pub access_token_expiry: u64,
    pub refresh_token_expiry: u64,
    pub frontend_url: String,
    pub cookie_secure: bool,
    pub cookie_same_site: String,
    /// Argon2id parameters (DATABASE.md / PRD env example).
    pub argon2_memory_cost: u32,
    pub argon2_iterations: u32,
    pub argon2_parallelism: u32,
    /// Lifetime of a password-reset token, in seconds (default 1 hour).
    pub password_reset_expiry: u64,
    /// Cloudinary image storage (Phase 3). All three must be set for
    /// signed product-image uploads; when absent, the upload-signature
    /// endpoint reports IMAGE_STORAGE_NOT_CONFIGURED.
    pub cloudinary_cloud_name: Option<String>,
    pub cloudinary_api_key: Option<String>,
    pub cloudinary_api_secret: Option<String>,
    /// Stripe is the sole payment provider (global store, USD only).
    pub stripe_secret_key: Option<String>,
    pub stripe_webhook_secret: Option<String>,
    /// Flat shipping rate in USD cents (Phase 4 pricing service).
    pub shipping_flat_rate_cents: i64,
    /// Orders at/above this post-discount subtotal (USD cents) ship free.
    pub free_shipping_threshold_cents: i64,
}

fn var_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn parse_or<T: std::str::FromStr>(key: &str, default: T) -> anyhow::Result<T>
where
    T::Err: std::fmt::Display,
{
    match std::env::var(key) {
        Ok(raw) => raw
            .parse::<T>()
            .map_err(|e| anyhow::anyhow!("invalid value for {key}: {e}")),
        Err(_) => Ok(default),
    }
}

impl AppConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();

        let app_env = var_or("APP_ENV", "development");
        let production = app_env == "production";

        // Secrets are required in production; development gets explicit
        // dev-only defaults so a fresh clone can start.
        let jwt_access_secret = match std::env::var("JWT_ACCESS_SECRET") {
            Ok(v) if !v.is_empty() && v != "replace_with_strong_secret" => v,
            _ if production => bail!("JWT_ACCESS_SECRET must be set in production"),
            _ => "dev-only-access-secret-change-me".to_string(),
        };
        let jwt_refresh_secret = match std::env::var("JWT_REFRESH_SECRET") {
            Ok(v) if !v.is_empty() && v != "replace_with_another_strong_secret" => v,
            _ if production => bail!("JWT_REFRESH_SECRET must be set in production"),
            _ => "dev-only-refresh-secret-change-me".to_string(),
        };

        let cookie_same_site = var_or("COOKIE_SAME_SITE", "lax").to_lowercase();
        validate_cookie_same_site(&cookie_same_site)?;

        Ok(Self {
            app_env,
            server_host: var_or("SERVER_HOST", "127.0.0.1"),
            server_port: parse_or("SERVER_PORT", 8080u16).context("SERVER_PORT")?,
            mongodb_uri: var_or(
                "MONGODB_URI",
                "mongodb://localhost:27017/?replicaSet=rs0",
            ),
            mongodb_database: var_or("MONGODB_DATABASE", "cartznz"),
            jwt_access_secret,
            jwt_refresh_secret,
            access_token_expiry: parse_or("ACCESS_TOKEN_EXPIRY", 900u64)?,
            refresh_token_expiry: parse_or("REFRESH_TOKEN_EXPIRY", 604_800u64)?,
            frontend_url: var_or("FRONTEND_URL", "http://localhost:3000"),
            cookie_secure: parse_or("COOKIE_SECURE", false)?,
            cookie_same_site,
            argon2_memory_cost: parse_or("ARGON2_MEMORY_COST", 19456u32)?,
            argon2_iterations: parse_or("ARGON2_ITERATIONS", 2u32)?,
            argon2_parallelism: parse_or("ARGON2_PARALLELISM", 1u32)?,
            password_reset_expiry: parse_or("PASSWORD_RESET_EXPIRY", 3600u64)?,
            cloudinary_cloud_name: std::env::var("CLOUDINARY_CLOUD_NAME")
                .ok()
                .filter(|v| !v.is_empty()),
            cloudinary_api_key: std::env::var("CLOUDINARY_API_KEY")
                .ok()
                .filter(|v| !v.is_empty()),
            cloudinary_api_secret: std::env::var("CLOUDINARY_API_SECRET")
                .ok()
                .filter(|v| !v.is_empty()),
            stripe_secret_key: std::env::var("STRIPE_SECRET_KEY")
                .ok()
                .filter(|v| !v.is_empty()),
            stripe_webhook_secret: std::env::var("STRIPE_WEBHOOK_SECRET")
                .ok()
                .filter(|v| !v.is_empty()),
            shipping_flat_rate_cents: parse_or("SHIPPING_FLAT_RATE_CENTS", 999i64)?,
            free_shipping_threshold_cents: parse_or("FREE_SHIPPING_THRESHOLD_CENTS", 7500i64)?,
        })
    }

    pub fn is_production(&self) -> bool {
        self.app_env == "production"
    }
}

pub fn validate_cookie_same_site(value: &str) -> anyhow::Result<()> {
    if ["lax", "strict", "none"].contains(&value) {
        Ok(())
    } else {
        bail!("COOKIE_SAME_SITE must be one of: lax, strict, none")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_site_accepts_valid_values() {
        for v in ["lax", "strict", "none"] {
            assert!(validate_cookie_same_site(v).is_ok());
        }
    }

    #[test]
    fn same_site_rejects_invalid_values() {
        assert!(validate_cookie_same_site("sometimes").is_err());
        assert!(validate_cookie_same_site("").is_err());
    }
}
