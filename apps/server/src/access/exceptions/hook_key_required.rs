use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn hook_key_required() -> HttpException {
    HttpException::new(
        StatusCode::UNAUTHORIZED,
        "activity is accepted only with the key the open office gave its hook",
    )
}
