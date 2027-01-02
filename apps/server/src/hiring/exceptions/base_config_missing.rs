use axum::http::StatusCode;

use crate::exceptions::http_exception::HttpException;
use crate::workspace::constants::OFFICE_CONFIG_FILE;

pub fn base_config_missing(base_branch: &str) -> HttpException {
    HttpException::new(
        StatusCode::CONFLICT,
        format!(
            "{base_branch} has no {OFFICE_CONFIG_FILE} to add the agent's room to; set the office up on {base_branch} first"
        ),
    )
}
