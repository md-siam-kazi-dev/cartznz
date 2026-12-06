use mongodb::Database;

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub config: std::sync::Arc<AppConfig>,
    /// MongoDB-backed auth rate limiter (see
    /// modules::auth::rate_limit) — shared across instances and
    /// persistent across restarts.
    pub rate_limiter: crate::modules::auth::rate_limit::RateLimiter,
    /// CJ Dropshipping credential store (encrypted API key + cached
    /// CJ tokens in the settings collection). Shared with the CJ
    /// client so key rotation takes effect immediately.
    pub cj_store: crate::modules::cj::credentials::CjCredentialStore,
    /// CJ Dropshipping API client (token cache + ~1 req/sec
    /// throttle live inside; see modules::cj::client).
    pub cj_client: crate::modules::cj::client::CjHttpClient,
}

impl AppState {
    pub fn new(db: Database, config: AppConfig) -> Self {
        let cj_store = crate::modules::cj::credentials::CjCredentialStore::new(
            &db,
            crate::modules::cj::credentials::CjCipher::from_jwt_secret(
                &config.jwt_access_secret,
            ),
        );
        let cj_client =
            crate::modules::cj::client::CjHttpClient::new(cj_store.clone());
        Self {
            rate_limiter: crate::modules::auth::rate_limit::RateLimiter::new(&db),
            db,
            config: std::sync::Arc::new(config),
            cj_store,
            cj_client,
        }
    }
}
