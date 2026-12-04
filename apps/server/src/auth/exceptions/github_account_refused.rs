use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn github_account_refused() -> HttpException {
    HttpException::new(
        StatusCode::FORBIDDEN,
        "only members of the office's GitHub organization can enter the office",
    )
}
