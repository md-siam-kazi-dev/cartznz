use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue},
    response::{IntoResponse, Response},
    routing::{get, patch, post},
    Json, Router,
};

use crate::{
    common::{
        client_ip::ClientIp,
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
    rate_limit::{REGISTER_LIMIT, REGISTER_WINDOW, RESET_LIMIT, RESET_WINDOW},
    service::{AuthService, IssuedSession},
};

type OkJson<T> = AppResult<(
    axum::http::StatusCode,
    Json<crate::common::responses::ApiResponse<T>>,
)>;

/// The standard 429 envelope plus a `Retry-After` header (seconds
/// until the throttling window resets). Envelope and status code are
/// unchanged from any other `TooManyRequests` response.
fn too_many_requests(message: &str, retry_after_secs: u64) -> Response {
    let mut response = AppError::TooManyRequests(message.to_string()).into_response();
    if let Ok(value) = HeaderValue::from_str(&retry_after_secs.max(1).to_string()) {
        response.headers_mut().insert(header::RETRY_AFTER, value);
    }
    response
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
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Json(input): Json<RegisterRequest>,
) -> AppResult<Response> {
    // Account-creation throttle: 3 requests/minute per IP. The
    // limiter is fail-closed — a store error rejects the attempt.
    let status = state
        .rate_limiter
        .throttle("register", &ip, REGISTER_LIMIT, REGISTER_WINDOW)
        .await?;
    if status.limited {
        return Ok(too_many_requests(
            "too many accounts created from this network; try again later",
            status.retry_after_secs,
        ));
    }
    let service = AuthService::new(&state.db, state.config.clone());
    let session = service.register(input, user_agent(&headers), Some(ip)).await?;
    Ok(session_response(&state, "account created", session))
}

async fn login(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Json(input): Json<LoginRequest>,
) -> AppResult<Response> {
    let email_key = input.email.trim().to_lowercase();
    // Fail-closed: a limiter store error rejects the attempt rather
    // than letting it through uncounted.
    let status = state.rate_limiter.login_status(&ip, &email_key).await?;
    if status.limited {
        return Ok(too_many_requests(
            "too many failed login attempts; try again later",
            status.retry_after_secs,
        ));
    }
    let service = AuthService::new(&state.db, state.config.clone());
    match service.login(input, user_agent(&headers), Some(ip.clone())).await {
        Ok(session) => {
            state.rate_limiter.record_login_success(&ip, &email_key).await?;
            Ok(session_response(&state, "signed in", session))
        }
        Err(err) => {
            if matches!(err, AppError::Unauthorized) {
                state.rate_limiter.record_login_failure(&ip, &email_key).await?;
            }
            Err(err)
        }
    }
}

/// Google sign-in. Mirrors the login handler's session response; the
/// failed-attempt limiter is keyed on (IP, "google") because there is
/// no email to key on until Google has verified the identity.
///
/// When Google sign-in is not configured the endpoint is disabled
/// (the service answers 501 before any database work), so there is
/// nothing to throttle and the limiter is skipped — this also keeps
/// the disabled-endpoint response independent of limiter health.
async fn google_login(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
    Json(input): Json<GoogleLoginRequest>,
) -> AppResult<Response> {
    let google_configured =
        state.config.google_client_id.is_some() && state.config.google_client_secret.is_some();
    if google_configured {
        let status = state.rate_limiter.login_status(&ip, "google").await?;
        if status.limited {
            return Ok(too_many_requests(
                "too many failed sign-in attempts; try again later",
                status.retry_after_secs,
            ));
        }
    }
    let service = AuthService::new(&state.db, state.config.clone());
    match service
        .google_login(input, user_agent(&headers), Some(ip.clone()))
        .await
    {
        Ok(session) => {
            if google_configured {
                state.rate_limiter.record_login_success(&ip, "google").await?;
            }
            Ok(session_response(&state, "signed in", session))
        }
        Err(err) => {
            if google_configured && matches!(err, AppError::Unauthorized) {
                state.rate_limiter.record_login_failure(&ip, "google").await?;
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

async fn refresh(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    headers: HeaderMap,
) -> AppResult<Response> {
    let token = cookies::get_cookie(&headers, cookies::REFRESH_COOKIE)
        .ok_or(AppError::Unauthorized)?;
    let service = AuthService::new(&state.db, state.config.clone());
    let session = service.refresh(&token, user_agent(&headers), Some(ip)).await?;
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
    ClientIp(ip): ClientIp,
    Json(input): Json<ForgotPasswordRequest>,
) -> AppResult<Response> {
    // Reset-request throttle: 3 per 15 minutes, enforced on BOTH the
    // IP and the email dimension — an attacker rotating IPs still
    // hits the per-email cap for a targeted account, and one network
    // cannot flood arbitrary inboxes. Fail-closed like the others.
    let by_ip = state
        .rate_limiter
        .throttle("forgot:ip", &ip, RESET_LIMIT, RESET_WINDOW)
        .await?;
    if by_ip.limited {
        return Ok(too_many_requests(
            "too many password reset requests; try again later",
            by_ip.retry_after_secs,
        ));
    }
    let email_key = input.email.trim().to_lowercase();
    let by_email = state
        .rate_limiter
        .throttle("forgot:email", &email_key, RESET_LIMIT, RESET_WINDOW)
        .await?;
    if by_email.limited {
        return Ok(too_many_requests(
            "too many password reset requests; try again later",
            by_email.retry_after_secs,
        ));
    }
    let service = AuthService::new(&state.db, state.config.clone());
    service.forgot_password(input).await?;
    // Generic message regardless of whether the account exists.
    Ok(responses::ok(
        "if an account with that email exists, a password reset link has been sent",
        serde_json::json!(null),
    )
    .into_response())
}

async fn reset_password(
    State(state): State<AppState>,
    ClientIp(ip): ClientIp,
    Json(input): Json<ResetPasswordRequest>,
) -> AppResult<Response> {
    // Reset-completion throttle: 3 per 15 minutes per IP (blunts
    // token-guessing against the reset endpoint). Fail-closed.
    let status = state
        .rate_limiter
        .throttle("reset:ip", &ip, RESET_LIMIT, RESET_WINDOW)
        .await?;
    if status.limited {
        return Ok(too_many_requests(
            "too many password reset attempts; try again later",
            status.retry_after_secs,
        ));
    }
    let service = AuthService::new(&state.db, state.config.clone());
    service.reset_password(input).await?;
    Ok(responses::ok("password has been reset", serde_json::json!(null)).into_response())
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
