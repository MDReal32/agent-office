use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn github_sign_in_not_configured() -> HttpException {
    HttpException::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "sign-in with github is not set up for the office",
    )
}
