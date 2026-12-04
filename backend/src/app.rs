use axum::{
    extract::{DefaultBodyLimit, Request, State},
    http::{header, HeaderName, HeaderValue, Method},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
    Router,
};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{common::errors::AppError, routes, state::AppState};

/// Global request-body cap (ARCHITECTURE.md §13.2). The largest
/// legitimate JSON payloads (product create/update, checkout) are far
/// below this; the Stripe webhook's raw body is also well under it.
pub const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

async fn not_found() -> impl IntoResponse {
    AppError::NotFound("route not found".to_string())
}

/// Security response headers on every API response (Phase 7,
/// ARCHITECTURE.md §13.2). This is a JSON API: `default-src 'none'`
/// plus `frame-ancestors 'none'` make any accidental HTML rendering
/// inert. HSTS is emitted only when enabled in config — it defaults
/// on in production and off in development (HSTS over plain-HTTP
/// localhost would pin a scheme the dev server cannot serve).
async fn security_headers(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    headers.insert(
        HeaderName::from_static("x-content-type-options"),
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        HeaderName::from_static("x-frame-options"),
        HeaderValue::from_static("DENY"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    headers.insert(
        HeaderName::from_static("permissions-policy"),
        HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
    );
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'"),
    );
    if state.config.hsts_enabled {
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000; includeSubDomains"),
        );
    }
    response
}

pub fn build_app(state: AppState) -> Router {
    let frontend_origin = state
        .config
        .frontend_url
        .parse::<HeaderValue>()
        .unwrap_or_else(|_| HeaderValue::from_static("http://localhost:3000"));

    // Strict CORS (ARCHITECTURE.md §13.2): exactly one allowlisted
    // origin (FRONTEND_URL) with credentials. A wildcard origin must
    // NEVER be combined with allow_credentials. Allowed headers are
    // the explicit set the storefront actually sends — Content-Type
    // (JSON bodies) and Idempotency-Key (order creation); cookies
    // ride the Cookie header, which CORS does not gate by name.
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
        .allow_headers([header::CONTENT_TYPE, HeaderName::from_static("idempotency-key")]);

    Router::new()
        // Health endpoints live both at the root (for load balancers /
        // platform checks) and under /api/v1 (for API consumers).
        .route("/health", get(routes::health))
        .route("/ready", get(routes::ready))
        .nest("/api/v1", routes::api_router())
        .fallback(not_found)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            security_headers,
        ))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

#[cfg(test)]
mod tests {
    //! HTTP-level tests against the real router — no database required.
    //! The MongoDB client is constructed with a 300 ms server-selection
    //! timeout against a port nothing listens on: client construction
    //! never connects, extractors reject unauthenticated requests
    //! before any query runs, and `/ready` is expected to report 503.
    use super::*;
    use axum::http::StatusCode;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use crate::config::{test_config, AppConfig};

    async fn test_router() -> Router {
        test_router_with(test_config()).await
    }

    async fn test_router_with(config: AppConfig) -> Router {
        let client = mongodb::Client::with_uri_str(
            "mongodb://127.0.0.1:27017/?serverSelectionTimeoutMS=300",
        )
        .await
        .expect("MongoDB client options parse without connecting");
        let db = client.database("cartznz_test");
        build_app(AppState::new(db, config))
    }

    async fn body_json(response: Response) -> serde_json::Value {
        let bytes = response
            .into_body()
            .collect()
            .await
            .expect("response body collects")
            .to_bytes();
        serde_json::from_slice(&bytes).expect("response body is JSON")
    }

    fn get(uri: &str) -> Request {
        Request::builder().uri(uri).body(axum::body::Body::empty()).unwrap()
    }

    #[tokio::test]
    async fn health_is_public_and_carries_security_headers() {
        let app = test_router().await;
        let response = app.oneshot(get("/health")).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get("x-content-type-options").unwrap(),
            "nosniff"
        );
        assert_eq!(response.headers().get("x-frame-options").unwrap(), "DENY");
        assert!(response.headers().get("content-security-policy").is_some());
        // HSTS is off for the dev/test config.
        assert!(response.headers().get("strict-transport-security").is_none());
        let body = body_json(response).await;
        assert_eq!(body["status"], "ok");
    }

    #[tokio::test]
    async fn hsts_header_appears_when_enabled() {
        let mut config = test_config();
        config.hsts_enabled = true;
        let app = test_router_with(config).await;
        let response = app.oneshot(get("/health")).await.unwrap();
        assert_eq!(
            response.headers().get("strict-transport-security").unwrap(),
            "max-age=31536000; includeSubDomains"
        );
    }

    #[tokio::test]
    async fn api_health_under_v1_prefix() {
        let app = test_router().await;
        let response = app.oneshot(get("/api/v1/health")).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn ready_reports_503_when_database_is_down() {
        let app = test_router().await;
        let response = app.oneshot(get("/ready")).await.unwrap();
        assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
        let body = body_json(response).await;
        assert_eq!(body["success"], false);
        assert_eq!(body["error"]["code"], "SERVICE_UNAVAILABLE");
    }

    #[tokio::test]
    async fn unknown_route_returns_404_envelope() {
        let app = test_router().await;
        let response = app.oneshot(get("/api/v1/definitely-not-a-route")).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        // Security headers apply to error responses too.
        assert!(response.headers().get("x-content-type-options").is_some());
        let body = body_json(response).await;
        assert_eq!(body["success"], false);
        assert_eq!(body["error"]["code"], "NOT_FOUND");
    }

    #[tokio::test]
    async fn protected_routes_return_401_without_cookies() {
        let app = test_router().await;
        for uri in ["/api/v1/auth/me", "/api/v1/cart", "/api/v1/orders"] {
            let response = app.clone().oneshot(get(uri)).await.unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "GET {uri}");
            let body = body_json(response).await;
            assert_eq!(body["error"]["code"], "UNAUTHORIZED", "GET {uri}");
        }
    }

    #[tokio::test]
    async fn admin_routes_return_401_without_cookies() {
        let app = test_router().await;
        for uri in ["/api/v1/admin/ping", "/api/v1/admin/orders"] {
            let response = app.clone().oneshot(get(uri)).await.unwrap();
            assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "GET {uri}");
        }
    }

    #[tokio::test]
    async fn malformed_json_body_is_400() {
        let app = test_router().await;
        let request = Request::builder()
            .method("POST")
            .uri("/api/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from("{not json"))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn missing_required_fields_are_422() {
        // Axum's Json extractor rejects bodies that fail serde
        // deserialization (e.g. missing required fields) with 422,
        // before the handler — and therefore before any DB access.
        let app = test_router().await;
        let request = Request::builder()
            .method("POST")
            .uri("/api/v1/auth/register")
            .header(header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from("{}"))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn google_login_reports_501_when_not_configured() {
        // test_config has no Google credentials: the endpoint must
        // report GOOGLE_AUTH_NOT_CONFIGURED (501) before any DB or
        // network access happens.
        let app = test_router().await;
        let request = Request::builder()
            .method("POST")
            .uri("/api/v1/auth/google")
            .header(header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(
                r#"{"code":"any-code","redirect_uri":"http://localhost:3000/api/auth/google/callback"}"#,
            ))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
        let body = body_json(response).await;
        assert_eq!(body["success"], false);
        assert_eq!(body["error"]["code"], "GOOGLE_AUTH_NOT_CONFIGURED");
    }

    #[tokio::test]
    async fn oversized_body_is_413() {
        let app = test_router().await;
        let mut payload = String::from("{\"email\":\"a@b.c\",\"password\":\"");
        payload.push_str(&"x".repeat(MAX_BODY_BYTES + 1));
        payload.push_str("\"}");
        let request = Request::builder()
            .method("POST")
            .uri("/api/v1/auth/login")
            .header(header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(payload))
            .unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn cors_allows_only_the_configured_origin() {
        let app = test_router().await;

        let allowed = Request::builder()
            .uri("/health")
            .header(header::ORIGIN, "http://localhost:3000")
            .body(axum::body::Body::empty())
            .unwrap();
        let response = app.clone().oneshot(allowed).await.unwrap();
        assert_eq!(
            response.headers().get("access-control-allow-origin").unwrap(),
            "http://localhost:3000"
        );

        // A foreign origin is never reflected back: tower-http may
        // still emit the single configured origin, which browsers
        // reject for the foreign caller — the security property is
        // that the response never authorizes the request's origin.
        let disallowed = Request::builder()
            .uri("/health")
            .header(header::ORIGIN, "https://evil.example")
            .body(axum::body::Body::empty())
            .unwrap();
        let response = app.oneshot(disallowed).await.unwrap();
        assert_ne!(
            response
                .headers()
                .get("access-control-allow-origin")
                .map(|v| v.to_str().unwrap()),
            Some("https://evil.example")
        );
    }
}
