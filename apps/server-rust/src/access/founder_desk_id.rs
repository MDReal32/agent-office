use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use super::exceptions::sign_in_required::sign_in_required;
use crate::exceptions::http_exception::HttpException;

/// The desk of the founder signed in, which `check_office_access` puts on the request from their
/// access token, so it is there on every route but sign-in and the hooks' activity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FounderDeskId(pub String);

impl<S: Send + Sync> FromRequestParts<S> for FounderDeskId {
    type Rejection = HttpException;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts.extensions.get::<Self>().cloned().ok_or_else(sign_in_required)
    }
}
