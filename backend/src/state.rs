use mongodb::Database;

use crate::config::AppConfig;

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub config: std::sync::Arc<AppConfig>,
    /// In-memory login attempt limiter (MVP — see modules::auth::rate_limit).
    pub login_limiter: std::sync::Arc<crate::modules::auth::rate_limit::LoginRateLimiter>,
}

impl AppState {
    pub fn new(db: Database, config: AppConfig) -> Self {
        Self {
            db,
            config: std::sync::Arc::new(config),
            login_limiter: std::sync::Arc::new(
                crate::modules::auth::rate_limit::LoginRateLimiter::default(),
            ),
        }
    }
}
