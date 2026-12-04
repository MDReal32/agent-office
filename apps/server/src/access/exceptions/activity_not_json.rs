use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn activity_not_json() -> HttpException {
    HttpException::new(
        StatusCode::UNSUPPORTED_MEDIA_TYPE,
        "activity is accepted only as application/json",
    )
}
