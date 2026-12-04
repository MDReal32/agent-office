use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn sign_in_required() -> HttpException {
    HttpException::new(StatusCode::UNAUTHORIZED, "sign in to enter the office")
}
