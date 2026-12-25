use super::exceptions::superadmin_required::superadmin_required;
use super::founder_desk_id::FounderDeskId;
use crate::app::office_state::OfficeState;
use crate::exceptions::http_exception::HttpException;

/// Refuses anyone but the superadmin, whose founder desk is named after their GitHub login.
pub fn check_superadmin(state: &OfficeState, founder_desk_id: &FounderDeskId) -> Result<(), HttpException> {
    if !state.superadmin.owns_desk(&founder_desk_id.0)? {
        return Err(superadmin_required());
    }

    Ok(())
}
