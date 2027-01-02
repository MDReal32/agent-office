use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use super::check_superadmin::check_superadmin;
use super::founder_desk_id::FounderDeskId;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;

/// The superadmin's desk, for a route only the superadmin may use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuperadminDeskId(pub String);

impl FromRequestParts<OfficeState> for SuperadminDeskId {
    type Rejection = HttpException;

    async fn from_request_parts(parts: &mut Parts, state: &OfficeState) -> Result<Self, Self::Rejection> {
        let founder_desk_id = FounderDeskId::from_request_parts(parts, state).await?;
        check_superadmin(state, &founder_desk_id)?;

        Ok(Self(founder_desk_id.0))
    }
}
