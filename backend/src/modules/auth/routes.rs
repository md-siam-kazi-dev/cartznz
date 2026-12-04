use axum::{
    extract::State,
    http::{header, HeaderMap},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};

use crate::{
    common::{
        errors::{AppError, AppResult},
        responses,
    },
    modules::users::{dto::UserResponse, service::UserService},
    state::AppState,
};

use super::{
    cookies,
    dto::*,
    extractor::AuthUser,
    service::{AuthService, IssuedSession},
};

type OkJson<T> = AppResult<(
    axum::http::StatusCode,
    Json<crate::common::responses::ApiResponse<T>>,
)>;

fn client_ip(headers: &HeaderMap) -> String {
    for name in ["x-forwarded-for", "x-real-ip"] {
        if let Some(value) = headers.get(name).and_then(|v| v.to_str().ok()) {
            if let Some(first) = value.split(',').next() {
                let ip = first.trim();
                if !ip.is_empty() {
                    return ip.to_string();
                }
            }
        }
    }
    "unknown".to_string()
}

fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string())
}

fn session_response(state: &AppState, message: &str, session: IssuedSession) -> Response {
    let (status, body) = responses::ok(message, session.user);
    let mut response = (status, body).into_response();
    cookies::set_auth_cookies(
        response.headers_mut(),
        &state.config,
        &session.access_token,
        &session.refresh_token,
    );
    response
}

async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<RegisterRequest>,
) -> AppResult<Response> {
    let service = AuthService::new(&state.db, state.config.clone());
    let session = service
        .register(input, user_agent(&headers), Some(client_ip(&headers)))
        .await?;
    Ok(session_response(&state, "account created", session))
}

async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<LoginRequest>,
) -> AppResult<Response> {
    let ip = client_ip(&headers);
    let email_key = input.email.trim().to_lowercase();
    if state.login_limiter.is_limited(&ip, &email_key) {
        return Err(AppError::TooManyRequests(
            "too many failed login attempts; try again later".into(),
        ));
    }
    let service = AuthService::new(&state.db, state.config.clone());
    match service.login(input, user_agent(&headers), Some(ip.clone())).await {
        Ok(session) => {
            state.login_limiter.record_success(&ip, &email_key);
            Ok(session_response(&state, "signed in", session))
        }
        Err(err) => {
            if matches!(err, AppError::Unauthorized) {
                state.login_limiter.record_failure(&ip, &email_key);
            }
            Err(err)
        }
    }
}

/// Google sign-in. Mirrors the login handler's session response; the
/// failed-attempt limiter is keyed on (IP, "google") because there is
/// no email to key on until Google has verified the identity.
async fn google_login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(input): Json<GoogleLoginRequest>,
) -> AppResult<Response> {
    let ip = client_ip(&headers);
    if state.login_limiter.is_limited(&ip, "google") {
        return Err(AppError::TooManyRequests(
            "too many failed sign-in attempts; try again later".into(),
        ));
    }
    let service = AuthService::new(&state.db, state.config.clone());
    match service
        .google_login(input, user_agent(&headers), Some(ip.clone()))
        .await
    {
        Ok(session) => {
            state.login_limiter.record_success(&ip, "google");
            Ok(session_response(&state, "signed in", session))
        }
        Err(err) => {
            if matches!(err, AppError::Unauthorized) {
                state.login_limiter.record_failure(&ip, "google");
            }
            Err(err)
        }
    }
}

async fn logout(State(state): State<AppState>, headers: HeaderMap) -> AppResult<Response> {
    let service = AuthService::new(&state.db, state.config.clone());
    let refresh = cookies::get_cookie(&headers, cookies::REFRESH_COOKIE);
    service.logout(refresh.as_deref()).await?;
    let (status, body) = responses::ok("signed out", serde_json::json!(null));
    let mut response = (status, body).into_response();
    cookies::clear_auth_cookies(response.headers_mut(), &state.config);
    Ok(response)
}

async fn refresh(State(state): State<AppState>, headers: HeaderMap) -> AppResult<Response> {
    let token = cookies::get_cookie(&headers, cookies::REFRESH_COOKIE)
        .ok_or(AppError::Unauthorized)?;
    let service = AuthService::new(&state.db, state.config.clone());
    let session = service
        .refresh(&token, user_agent(&headers), Some(client_ip(&headers)))
        .await?;
    Ok(session_response(&state, "session refreshed", session))
}

async fn me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> OkJson<UserResponse> {
    let users = UserService::new(&state.db);
    let user = users.get_response_by_id(auth.user_id).await?;
    Ok(responses::ok("current user", user))
}

async fn forgot_password(
    State(state): State<AppState>,
    Json(input): Json<ForgotPasswordRequest>,
) -> OkJson<serde_json::Value> {
    let service = AuthService::new(&state.db, state.config.clone());
    service.forgot_password(input).await?;
    // Generic message regardless of whether the account exists.
    Ok(responses::ok(
        "if an account with that email exists, a password reset link has been sent",
        serde_json::json!(null),
    ))
}

async fn reset_password(
    State(state): State<AppState>,
    Json(input): Json<ResetPasswordRequest>,
) -> OkJson<serde_json::Value> {
    let service = AuthService::new(&state.db, state.config.clone());
    service.reset_password(input).await?;
    Ok(responses::ok("password has been reset", serde_json::json!(null)))
}

async fn change_password(
    State(state): State<AppState>,
    auth: AuthUser,
    headers: HeaderMap,
    Json(input): Json<ChangePasswordRequest>,
) -> OkJson<serde_json::Value> {
    let service = AuthService::new(&state.db, state.config.clone());
    let refresh = cookies::get_cookie(&headers, cookies::REFRESH_COOKIE);
    service
        .change_password(auth.user_id, refresh.as_deref(), input)
        .await?;
    Ok(responses::ok("password changed", serde_json::json!(null)))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/google", post(google_login))
        .route("/auth/logout", post(logout))
        .route("/auth/refresh", post(refresh))
        .route("/auth/me", get(me))
        .route("/auth/forgot-password", post(forgot_password))
        .route("/auth/reset-password", post(reset_password))
        .route("/auth/change-password", patch(change_password))
}
