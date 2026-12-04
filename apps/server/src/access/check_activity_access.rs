use axum::http::{HeaderMap, header};

use super::exceptions::activity_not_json::activity_not_json;
use super::exceptions::browser_request::browser_request;
use super::exceptions::foreign_host::foreign_host;
use super::is_json_request::is_json_request;
use super::is_loopback_request::is_loopback_request;
use crate::exceptions::http_exception::HttpException;

/// Claude Code's hooks report activity from this machine with no sign-in, so the route stays out of
/// a web page's reach instead: a loopback host stops DNS rebinding, a browser always sends an
/// `Origin` with a cross-site post and Claude Code never does, and a JSON body is one a page cannot
/// post across sites without a CORS preflight, which the office never answers.
pub fn check_activity_access(headers: &HeaderMap) -> Result<(), HttpException> {
    if !is_loopback_request(headers) {
        return Err(foreign_host());
    }
    if headers.contains_key(header::ORIGIN) {
        return Err(browser_request());
    }
    if !is_json_request(headers) {
        return Err(activity_not_json());
    }

    Ok(())
}
