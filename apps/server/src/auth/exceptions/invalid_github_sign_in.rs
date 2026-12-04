use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn invalid_github_sign_in() -> HttpException {
    HttpException::new(
        StatusCode::UNAUTHORIZED,
        "the github sign-in expired or was already used, start it again",
    )
}
