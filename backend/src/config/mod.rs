use anyhow::{bail, Context};

use crate::common::client_ip::TrustedProxies;

/// Application configuration loaded from environment variables.
/// See ARCHITECTURE.md section 17.2 and backend/.env.example.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub app_env: String,
    pub server_host: String,
    pub server_port: u16,
    pub mongodb_uri: String,
    /// True when MONGODB_URI was set explicitly in the environment
    /// (production must not silently fall back to the localhost default).
    pub mongodb_uri_explicit: bool,
    pub mongodb_database: String,
    pub jwt_access_secret: String,
    pub jwt_refresh_secret: String,
    pub access_token_expiry: u64,
    pub refresh_token_expiry: u64,
    pub frontend_url: String,
    /// Reverse proxies whose `X-Forwarded-For` / `X-Real-IP` headers
    /// may be trusted for client-IP resolution (TRUSTED_PROXIES,
    /// comma-separated IPs/CIDRs). Empty (the default) trusts no
    /// forwarding headers: the connection peer address is the client
    /// IP. See docs/security/SECURITY_ARCHITECTURE.md.
    pub trusted_proxies: TrustedProxies,
    pub cookie_secure: bool,
    pub cookie_same_site: String,
    /// Emit Strict-Transport-Security. Defaults to true in production
    /// (APP_ENV=production); override with ENABLE_HSTS=false only behind
    /// a proxy that already sets HSTS.
    pub hsts_enabled: bool,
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
    /// Google sign-in (OAuth 2.0 web client). Both must be set for
    /// POST /auth/google to work; when absent, the endpoint reports
    /// GOOGLE_AUTH_NOT_CONFIGURED. Optional in every environment —
    /// email/password auth never depends on it.
    pub google_client_id: Option<String>,
    pub google_client_secret: Option<String>,
    /// ImgBB image storage: when set, admins can upload product
    /// images through the backend (POST /admin/products/images/upload)
    /// and get back hosted URLs. When absent, that endpoint reports
    /// IMAGE_STORAGE_NOT_CONFIGURED; pasting image URLs is unaffected.
    pub imgbb_api_key: Option<String>,
    /// Automation API shared secret (scheduled blog publishing).
    /// When unset, /automation/* reports not-configured.
    pub automation_api_key: Option<String>,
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

        // A malformed TRUSTED_PROXIES entry is a startup error in
        // every environment: silently ignoring it would either widen
        // proxy trust or disable forwarding-header support unnoticed.
        let trusted_proxies = TrustedProxies::parse(&var_or("TRUSTED_PROXIES", ""))
            .map_err(|e| anyhow::anyhow!("invalid TRUSTED_PROXIES: {e}"))?;
        if production && trusted_proxies.is_empty() {
            // Not fatal: direct-to-backend deployments are legitimate.
            // But behind a proxy/BFF an empty list means every request
            // resolves to the proxy's own address, collapsing per-IP
            // throttles into one shared bucket — flag it loudly.
            tracing::warn!(
                "TRUSTED_PROXIES is empty in production: client IPs resolve to the \
                 direct connection peer. If a proxy or BFF fronts this backend, set \
                 TRUSTED_PROXIES to its addresses so per-IP throttling keys on the \
                 real client."
            );
        }

        let mongodb_uri_explicit = std::env::var("MONGODB_URI")
            .map(|v| !v.trim().is_empty())
            .unwrap_or(false);

        // Secure cookies are mandatory in production; COOKIE_SECURE can
        // only relax this in development.
        let cookie_secure = parse_or("COOKIE_SECURE", production)? || production;

        let config = Self {
            app_env,
            server_host: var_or("SERVER_HOST", "127.0.0.1"),
            // Platform-assigned port wins: Vercel's Rust runtime (and
            // most PaaS hosts) inject PORT and expect the server to
            // listen on exactly that port; SERVER_PORT is the explicit
            // local/self-hosted setting.
            server_port: match std::env::var("PORT") {
                Ok(p) if !p.trim().is_empty() => {
                    p.trim().parse::<u16>().context("PORT")?
                }
                _ => parse_or("SERVER_PORT", 8080u16).context("SERVER_PORT")?,
            },
            mongodb_uri: var_or(
                "MONGODB_URI",
                "mongodb://localhost:27017/?replicaSet=rs0",
            ),
            mongodb_uri_explicit,
            mongodb_database: var_or("MONGODB_DATABASE", "cartznz"),
            jwt_access_secret,
            jwt_refresh_secret,
            access_token_expiry: parse_or("ACCESS_TOKEN_EXPIRY", 900u64)?,
            refresh_token_expiry: parse_or("REFRESH_TOKEN_EXPIRY", 604_800u64)?,
            frontend_url: var_or("FRONTEND_URL", "http://localhost:3000"),
            trusted_proxies,
            cookie_secure,
            cookie_same_site,
            hsts_enabled: parse_or("ENABLE_HSTS", production)?,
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
            google_client_id: std::env::var("GOOGLE_CLIENT_ID")
                .ok()
                .filter(|v| !v.is_empty()),
            google_client_secret: std::env::var("GOOGLE_CLIENT_SECRET")
                .ok()
                .filter(|v| !v.is_empty()),
            imgbb_api_key: std::env::var("IMGBB_API_KEY")
                .ok()
                .filter(|v| !v.is_empty()),
            automation_api_key: std::env::var("AUTOMATION_API_KEY")
                .ok()
                .filter(|v| !v.is_empty()),
            shipping_flat_rate_cents: parse_or("SHIPPING_FLAT_RATE_CENTS", 999i64)?,
            free_shipping_threshold_cents: parse_or("FREE_SHIPPING_THRESHOLD_CENTS", 7500i64)?,
        };
        validate_config(&config)?;
        Ok(config)
    }

    pub fn is_production(&self) -> bool {
        self.app_env == "production"
    }
}

/// Placeholder / development-only secret values that must never be used
/// outside local development.
const FORBIDDEN_SECRETS: &[&str] = &[
    "replace_with_strong_secret",
    "replace_with_another_strong_secret",
    "dev-only-access-secret-change-me",
    "dev-only-refresh-secret-change-me",
    "change-me",
    "changeme",
    "secret",
];

fn check_jwt_secret(name: &str, value: &str) -> anyhow::Result<()> {
    if FORBIDDEN_SECRETS.contains(&value) || value.starts_with("replace") {
        bail!("{name} is set to a placeholder/development value; refusing to boot in production");
    }
    if value.len() < 32 {
        bail!("{name} must be at least 32 characters in production");
    }
    Ok(())
}

/// Fail-fast configuration validation (Phase 7 hardening).
///
/// Development mode stays permissive (explicit dev defaults let a fresh
/// clone boot). Production mode (`APP_ENV=production`) refuses to boot
/// with placeholder or weak JWT secrets, a non-explicit MongoDB URI,
/// missing or test-mode Stripe keys, a non-HTTPS frontend URL, or
/// insecure cookies — misconfiguration must surface at deploy time, not
/// as a silent security hole at runtime. Pure function: unit-tested.
pub fn validate_config(config: &AppConfig) -> anyhow::Result<()> {
    validate_cookie_same_site(&config.cookie_same_site)?;
    if config.cookie_same_site == "none" && !config.cookie_secure {
        bail!("COOKIE_SAME_SITE=none requires COOKIE_SECURE=true (browsers reject None cookies without Secure)");
    }
    if !config.is_production() {
        return Ok(());
    }

    check_jwt_secret("JWT_ACCESS_SECRET", &config.jwt_access_secret)?;
    check_jwt_secret("JWT_REFRESH_SECRET", &config.jwt_refresh_secret)?;
    if config.jwt_access_secret == config.jwt_refresh_secret {
        bail!("JWT_ACCESS_SECRET and JWT_REFRESH_SECRET must be different values");
    }

    if !config.mongodb_uri_explicit || config.mongodb_uri.trim().is_empty() {
        bail!("MONGODB_URI must be set explicitly in production (no localhost default)");
    }

    let stripe_key = config
        .stripe_secret_key
        .as_deref()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| anyhow::anyhow!("STRIPE_SECRET_KEY must be set in production"))?;
    if stripe_key.starts_with("sk_test_") {
        bail!("STRIPE_SECRET_KEY is a TEST key (sk_test_...); production requires a live key (sk_live_...) — test keys would silently run the live store in test mode");
    }
    if !stripe_key.starts_with("sk_live_") {
        bail!("STRIPE_SECRET_KEY must be a live key (sk_live_...) in production");
    }
    if config
        .stripe_webhook_secret
        .as_deref()
        .filter(|v| !v.is_empty())
        .is_none()
    {
        bail!("STRIPE_WEBHOOK_SECRET must be set in production (webhooks cannot be verified without it)");
    }

    if !config.frontend_url.starts_with("https://") {
        bail!("FRONTEND_URL must use https:// in production (it is the CORS allowlist origin and the cookie/CORS trust boundary)");
    }
    if !config.cookie_secure {
        bail!("COOKIE_SECURE must be true in production");
    }
    Ok(())
}

/// A complete, valid development-mode config for unit tests across the
/// crate. Production variants are derived from it by mutation in the
/// config tests below.
#[cfg(test)]
pub(crate) fn test_config() -> AppConfig {
    AppConfig {
        app_env: "test".to_string(),
        server_host: "127.0.0.1".to_string(),
        server_port: 8080,
        mongodb_uri: "mongodb://localhost:27017".to_string(),
        mongodb_uri_explicit: false,
        mongodb_database: "cartznz_test".to_string(),
        jwt_access_secret: "test-access-secret".to_string(),
        jwt_refresh_secret: "test-refresh-secret".to_string(),
        access_token_expiry: 900,
        refresh_token_expiry: 604_800,
        frontend_url: "http://localhost:3000".to_string(),
        trusted_proxies: TrustedProxies::default(),
        cookie_secure: false,
        cookie_same_site: "lax".to_string(),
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

    /// A production config that passes every rule; each test below
    /// breaks exactly one rule.
    fn valid_production_config() -> AppConfig {
        let mut config = test_config();
        config.app_env = "production".to_string();
        config.jwt_access_secret = "a".repeat(40);
        config.jwt_refresh_secret = "b".repeat(40);
        config.mongodb_uri = "mongodb+srv://cluster.example.net/cartznz".to_string();
        config.mongodb_uri_explicit = true;
        config.stripe_secret_key = Some("sk_live_example_value".to_string());
        config.stripe_webhook_secret = Some("whsec_example_value".to_string());
        config.frontend_url = "https://shop.example.com".to_string();
        config.cookie_secure = true;
        config.hsts_enabled = true;
        config
    }

    #[test]
    fn development_config_is_permissive() {
        assert!(validate_config(&test_config()).is_ok());
    }

    #[test]
    fn test_config_trusts_no_proxies_by_default() {
        // The safe default: no forwarding headers are trusted, so
        // client IP is always the connection peer (audit H-1).
        assert!(test_config().trusted_proxies.is_empty());
    }

    #[test]
    fn valid_production_config_passes() {
        assert!(validate_config(&valid_production_config()).is_ok());
    }

    #[test]
    fn production_rejects_weak_and_placeholder_secrets() {
        let mut config = valid_production_config();
        config.jwt_access_secret = "short".to_string();
        assert!(validate_config(&config).is_err());

        let mut config = valid_production_config();
        config.jwt_refresh_secret = "dev-only-refresh-secret-change-me".to_string();
        assert!(validate_config(&config).is_err());
    }

    #[test]
    fn production_rejects_identical_secrets() {
        let mut config = valid_production_config();
        config.jwt_refresh_secret = config.jwt_access_secret.clone();
        assert!(validate_config(&config).is_err());
    }

    #[test]
    fn production_requires_explicit_mongodb_uri() {
        let mut config = valid_production_config();
        config.mongodb_uri_explicit = false;
        assert!(validate_config(&config).is_err());
    }

    #[test]
    fn production_requires_live_stripe_keys() {
        let mut config = valid_production_config();
        config.stripe_secret_key = None;
        assert!(validate_config(&config).is_err());

        let mut config = valid_production_config();
        config.stripe_secret_key = Some("sk_test_example_value".to_string());
        assert!(validate_config(&config).is_err());

        let mut config = valid_production_config();
        config.stripe_webhook_secret = None;
        assert!(validate_config(&config).is_err());
    }

    #[test]
    fn production_requires_https_frontend_and_secure_cookies() {
        let mut config = valid_production_config();
        config.frontend_url = "http://shop.example.com".to_string();
        assert!(validate_config(&config).is_err());

        let mut config = valid_production_config();
        config.cookie_secure = false;
        assert!(validate_config(&config).is_err());
    }

    #[test]
    fn same_site_none_requires_secure_in_any_env() {
        let mut config = test_config();
        config.cookie_same_site = "none".to_string();
        config.cookie_secure = false;
        assert!(validate_config(&config).is_err());
        config.cookie_secure = true;
        assert!(validate_config(&config).is_ok());
    }
}
