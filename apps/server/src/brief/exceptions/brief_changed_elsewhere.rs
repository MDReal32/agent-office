use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn brief_changed_elsewhere() -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        "the company brief was changed since you opened it; copy your text, open it again and add your change",
    )
}
