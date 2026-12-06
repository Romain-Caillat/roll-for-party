use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde_json::json;

/// Every error a handler can return. The wire shape is
/// `{ "error": { "code": "...", "message": "..." } }`: the front
/// dispatches on `code` and shows its own translated text; `message`
/// is for logs and humans reading the network tab, never for the UI.
#[derive(Debug)]
pub enum AppError {
    /// No NetBird identity and no screen token.
    Unauthenticated,
    /// Known caller, not allowed to do this (not the host, not seated…).
    Forbidden(&'static str),
    NotFound(&'static str),
    /// The request is understood but refused by a rule; the code says which.
    Refused(String),
    /// A dependency the request needs (today: the database) is down.
    ServiceUnavailable(&'static str),
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::Unauthenticated => (
                StatusCode::UNAUTHORIZED,
                "UNAUTHENTICATED".to_string(),
                "no NetBird identity".to_string(),
            ),
            Self::Forbidden(code) => (
                StatusCode::FORBIDDEN,
                code.to_string(),
                "not allowed".to_string(),
            ),
            Self::NotFound(code) => (
                StatusCode::NOT_FOUND,
                code.to_string(),
                "not found".to_string(),
            ),
            Self::Refused(code) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                code,
                "refused".to_string(),
            ),
            Self::ServiceUnavailable(code) => (
                StatusCode::SERVICE_UNAVAILABLE,
                code.to_string(),
                "a dependency is unavailable".to_string(),
            ),
            Self::Internal(detail) => {
                tracing::error!(%detail, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "INTERNAL_ERROR".to_string(),
                    "internal error".to_string(),
                )
            }
        };
        (
            status,
            Json(json!({ "error": { "code": code, "message": message } })),
        )
            .into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(e: sqlx::Error) -> Self {
        Self::Internal(e.to_string())
    }
}

impl From<rfp_shared::GameError> for AppError {
    fn from(e: rfp_shared::GameError) -> Self {
        Self::Refused(e.code)
    }
}
