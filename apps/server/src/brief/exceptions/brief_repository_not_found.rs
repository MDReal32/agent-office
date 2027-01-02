use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn brief_repository_not_found(repository: &str) -> HttpException {
    HttpException::new(
        StatusCode::NOT_FOUND,
        format!("the office has no repository called {repository}"),
    )
}
