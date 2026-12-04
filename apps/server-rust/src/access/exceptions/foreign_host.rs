use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn foreign_host() -> HttpException {
    HttpException::new(StatusCode::FORBIDDEN, "the office answers only on a loopback host")
}
