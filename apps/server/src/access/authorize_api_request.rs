use axum::extract::Request;
use axum::http::{Method, header};

use super::check_activity_access::check_activity_access;
use super::constants::{ACTIVITY_PATH, AUTH_PATH_PREFIX};
use super::exceptions::foreign_host::foreign_host;
use super::exceptions::foreign_origin::foreign_origin;
use super::exceptions::sign_in_required::sign_in_required;
use super::founder_desk_id::FounderDeskId;
use super::has_foreign_origin::has_foreign_origin;
use super::is_office_request::is_office_request;
use super::read_bearer_token::read_bearer_token;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;

/// The founder an API request is made for, None on the routes that take no sign-in, or why the
/// request is refused.
pub fn authorize_api_request(
    state: &OfficeState,
    request: &Request,
    api_path: &str,
) -> Result<Option<FounderDeskId>, HttpException> {
    let is_post = request.method() == Method::POST;
    if is_post && api_path == ACTIVITY_PATH {
        return check_activity_access(request.headers(), &state.hook_key).map(|()| None);
    }
    if !is_office_request(request.headers(), &state.settings.office_url) {
        return Err(foreign_host());
    }
    if has_foreign_origin(request.headers(), &state.settings.office_url) {
        return Err(foreign_origin());
    }
    if is_post && api_path.starts_with(AUTH_PATH_PREFIX) {
        return Ok(None);
    }

    let authorization = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    let Some(access_token) = read_bearer_token(authorization) else {
        return Err(sign_in_required());
    };

    state
        .access_tokens
        .find_founder_desk_id(access_token)?
        .map(|founder_desk_id| Some(FounderDeskId(founder_desk_id)))
        .ok_or_else(sign_in_required)
}
