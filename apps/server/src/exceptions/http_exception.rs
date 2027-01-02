use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};

use super::http_exception_body::HttpExceptionBody;

/// An error answered as `{ "message", "error", "statusCode" }`, the body Nest's exceptions have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpException {
    pub status: StatusCode,
    pub message: String,
}

impl HttpException {
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl IntoResponse for HttpException {
    fn into_response(self) -> Response {
        let body = HttpExceptionBody {
            message: &self.message,
            error: self.status.canonical_reason().unwrap_or("Error"),
            status_code: self.status.as_u16(),
        };
        (self.status, Json(body)).into_response()
    }
}
