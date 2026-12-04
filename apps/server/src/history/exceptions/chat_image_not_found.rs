use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn chat_image_not_found() -> HttpException {
    HttpException::new(StatusCode::NOT_FOUND, "the office has no image with this id")
}
