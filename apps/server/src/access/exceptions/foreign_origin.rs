use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn foreign_origin() -> HttpException {
    HttpException::new(StatusCode::FORBIDDEN, "the office answers only its own page")
}
