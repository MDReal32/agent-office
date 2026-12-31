use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn disconnection_gone() -> HttpException {
    HttpException::new(
        StatusCode::NOT_FOUND,
        "nobody asks about this repository any more; tell the coordinator again which one to disconnect",
    )
}
