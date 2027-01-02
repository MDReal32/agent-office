use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn conversation_not_writable(conversation_id: &str) -> HttpException {
    HttpException::new(
        StatusCode::BAD_REQUEST,
        format!("the office can't write to {conversation_id}: only PM and the department agents take messages here"),
    )
}
