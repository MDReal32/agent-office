use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn connection_gone() -> HttpException {
    HttpException::new(
        StatusCode::NOT_FOUND,
        "nobody asks about this repository any more; tell the coordinator again which one to connect",
    )
}
