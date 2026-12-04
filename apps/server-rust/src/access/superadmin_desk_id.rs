use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use super::exceptions::superadmin_required::superadmin_required;
use super::founder_desk_id::FounderDeskId;
use crate::app::office_state::OfficeState;
use crate::auth::constants::FOUNDER_DESK_PREFIX;
use crate::exceptions::http_exception::HttpException;

/// The superadmin's desk, for a route only the superadmin may use, whose founder desk is named after
/// their GitHub login.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuperadminDeskId(pub String);

impl FromRequestParts<OfficeState> for SuperadminDeskId {
    type Rejection = HttpException;

    async fn from_request_parts(parts: &mut Parts, state: &OfficeState) -> Result<Self, Self::Rejection> {
        let FounderDeskId(founder_desk_id) = FounderDeskId::from_request_parts(parts, state).await?;
        let Some(login) = state.superadmin.find()? else {
            return Err(superadmin_required());
        };
        if !founder_desk_id.eq_ignore_ascii_case(&format!("{FOUNDER_DESK_PREFIX}{login}")) {
            return Err(superadmin_required());
        }

        Ok(Self(founder_desk_id))
    }
}
