use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;

pub fn brief_study_under_way() -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        "the office is studying the company; wait until its brief is written",
    )
}
