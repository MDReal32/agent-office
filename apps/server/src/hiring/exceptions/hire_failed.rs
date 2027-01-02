use std::fmt::Display;

use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn hire_failed(reason: impl Display) -> HttpException {
    HttpException::new(
        StatusCode::BAD_GATEWAY,
        format!("the hire's pull request couldn't be opened: {reason}"),
    )
}
