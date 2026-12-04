use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn github_unavailable() -> HttpException {
    HttpException::new(StatusCode::BAD_GATEWAY, "github could not answer the request")
}
