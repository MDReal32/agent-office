use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn connection_under_way() -> HttpException {
    HttpException::new(StatusCode::CONFLICT, "the repository is being connected right now")
}
