use axum::http::StatusCode;
use serde_json::Value;

/// An answer of the office, its body as text and read as JSON, or `Null` when it is no JSON.
#[derive(Debug, Clone)]
pub struct OfficeResponse {
    pub status: StatusCode,
    pub text: String,
    pub body: Value,
}
