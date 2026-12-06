use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Central application error — ARCHITECTURE.md sections 7.3 and 14.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("validation error: {0}")]
    Validation(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error("forbidden")]
    Forbidden,
    #[error("not found: {0}")]
    NotFound(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("insufficient stock: {0}")]
    InsufficientStock(String),
    #[error("database error: {0}")]
    Database(String),
    #[error("service unavailable: {0}")]
    ServiceUnavailable(String),
    /// An upstream provider (e.g. the image host) failed or returned
    /// an unusable response; the message is safe to show the caller.
    #[error("bad gateway: {0}")]
    BadGateway(String),
    #[error("too many requests: {0}")]
    TooManyRequests(String),
    #[error("image storage is not configured: {0}")]
    StorageNotConfigured(String),
    #[error("payment provider is not configured: {0}")]
    PaymentNotConfigured(String),
    #[error("google sign-in is not configured: {0}")]
    GoogleAuthNotConfigured(String),
    #[error("cj dropshipping is not configured: {0}")]
    CjNotConfigured(String),
    #[error("bad request: {0}")]
    BadRequest(String),
    /// The caller is authenticated but has no delivered purchase of the
    /// product they tried to review (PRD section 5.8).
    #[error("not purchased: {0}")]
    NotPurchased(String),
    #[error("internal error: {0}")]
    Internal(String),
}

impl AppError {
    pub fn status(&self) -> StatusCode {
        match self {
            Self::Validation(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::Unauthorized => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::InsufficientStock(_) => StatusCode::UNPROCESSABLE_ENTITY,
            Self::ServiceUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::BadGateway(_) => StatusCode::BAD_GATEWAY,
            Self::TooManyRequests(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::StorageNotConfigured(_)
            | Self::PaymentNotConfigured(_)
            | Self::GoogleAuthNotConfigured(_)
            | Self::CjNotConfigured(_) => StatusCode::NOT_IMPLEMENTED,
            Self::BadRequest(_) => StatusCode::BAD_REQUEST,
            Self::NotPurchased(_) => StatusCode::FORBIDDEN,
            Self::Database(_) | Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::Validation(_) => "VALIDATION_ERROR",
            Self::Unauthorized => "UNAUTHORIZED",
            Self::Forbidden => "FORBIDDEN",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Conflict(_) => "CONFLICT",
            Self::InsufficientStock(_) => "INSUFFICIENT_STOCK",
            Self::ServiceUnavailable(_) => "SERVICE_UNAVAILABLE",
            Self::BadGateway(_) => "BAD_GATEWAY",
            Self::TooManyRequests(_) => "RATE_LIMITED",
            Self::StorageNotConfigured(_) => "IMAGE_STORAGE_NOT_CONFIGURED",
            Self::PaymentNotConfigured(_) => "PAYMENT_NOT_CONFIGURED",
            Self::GoogleAuthNotConfigured(_) => "GOOGLE_AUTH_NOT_CONFIGURED",
            Self::CjNotConfigured(_) => "CJ_NOT_CONFIGURED",
            Self::BadRequest(_) => "BAD_REQUEST",
            Self::NotPurchased(_) => "NOT_PURCHASED",
            Self::Database(_) => "DATABASE_ERROR",
            Self::Internal(_) => "INTERNAL_SERVER_ERROR",
        }
    }

    /// Client-safe message: internal/database details are logged, not exposed.
    fn public_message(&self) -> String {
        match self {
            Self::Database(_) | Self::Internal(_) => "Something went wrong".to_string(),
            other => other.to_string(),
        }
    }
}

impl From<mongodb::error::Error> for AppError {
    fn from(err: mongodb::error::Error) -> Self {
        tracing::error!("database error: {err}");
        Self::Database(err.to_string())
    }
}

impl From<anyhow::Error> for AppError {
    fn from(err: anyhow::Error) -> Self {
        tracing::error!("internal error: {err:#}");
        Self::Internal(err.to_string())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status();
        let body = json!({
            "success": false,
            "message": self.public_message(),
            "error": {
                "code": self.code(),
                "details": [],
            }
        });
        (status, Json(body)).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;
