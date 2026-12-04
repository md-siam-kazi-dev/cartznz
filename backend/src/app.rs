use axum::{
    http::{HeaderValue, Method},
    response::IntoResponse,
    routing::get,
    Router,
};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};

use crate::{common::errors::AppError, routes, state::AppState};

async fn not_found() -> impl IntoResponse {
    AppError::NotFound("route not found".to_string())
}

pub fn build_app(state: AppState) -> Router {
    let frontend_origin = state
        .config
        .frontend_url
        .parse::<HeaderValue>()
        .unwrap_or_else(|_| HeaderValue::from_static("http://localhost:3000"));

    let cors = CorsLayer::new()
        .allow_origin(frontend_origin)
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers(Any);

    Router::new()
        // Health endpoints live both at the root (for load balancers /
        // platform checks) and under /api/v1 (for API consumers).
        .route("/health", get(routes::health))
        .route("/ready", get(routes::ready))
        .nest("/api/v1", routes::api_router())
        .fallback(not_found)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}
