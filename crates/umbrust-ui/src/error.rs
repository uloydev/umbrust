use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StudioError {
    #[error("Authentication error: {0}")]
    Auth(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Not found: {0}")]
    NotFound(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Internal server error: {0}")]
    Internal(String),
}

impl IntoResponse for StudioError {
    fn into_response(self) -> Response {
        let (status, err_msg) = match self {
            StudioError::Auth(msg) => (StatusCode::UNAUTHORIZED, msg),
            StudioError::Forbidden(msg) => (StatusCode::FORBIDDEN, msg),
            StudioError::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            StudioError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            StudioError::Database(msg) | StudioError::Internal(msg) => {
                (StatusCode::INTERNAL_SERVER_ERROR, msg)
            }
        };

        let body = Json(json!({
            "error": err_msg,
            "status": status.as_u16(),
        }));

        (status, body).into_response()
    }
}
