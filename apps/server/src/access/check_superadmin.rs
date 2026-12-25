use super::exceptions::superadmin_required::superadmin_required;
use super::founder_desk_id::FounderDeskId;
use crate::app::office_state::OfficeState;
use crate::auth::constants::FOUNDER_DESK_PREFIX;
use crate::exceptions::http_exception::HttpException;

/// Refuses anyone but the superadmin, whose founder desk is named after their GitHub login.
pub fn check_superadmin(state: &OfficeState, founder_desk_id: &FounderDeskId) -> Result<(), HttpException> {
    let Some(login) = state.superadmin.find()? else {
        return Err(superadmin_required());
    };
    if !founder_desk_id
        .0
        .eq_ignore_ascii_case(&format!("{FOUNDER_DESK_PREFIX}{login}"))
    {
        return Err(superadmin_required());
    }

    Ok(())
}
