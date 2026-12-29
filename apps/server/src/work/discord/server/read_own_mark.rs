use super::constants::{OFFICE_ID, OFFICE_ID_BYTES};
use super::office_mark::OfficeMark;
use crate::auth::generate_secret::generate_secret;
use crate::work::discord::send_error::SendError;
use crate::work::flow::work_tools::WorkTools;

/// This office's mark, with the id it made the first time and kept since.
pub fn read_own_mark(tools: &WorkTools) -> Result<OfficeMark, SendError> {
    let id = match tools.store.value::<String>(OFFICE_ID)? {
        Some(id) => id,
        None => {
            let id = generate_secret(OFFICE_ID_BYTES).map_err(|error| SendError::Unreachable(error.to_string()))?;
            tools.store.set_value(OFFICE_ID, &id)?;
            id
        }
    };

    Ok(OfficeMark::new(&tools.office_name, id))
}
