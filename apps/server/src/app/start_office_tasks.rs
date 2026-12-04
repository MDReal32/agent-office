use super::office_state::OfficeState;
use crate::database::database_error::DatabaseError;
use crate::history::start_chat_recorder::start_chat_recorder;

/// Starts what runs beside the routes for as long as the office does: the chat's recorder, which
/// first brings the chat back, and PM's session.
pub fn start_office_tasks(state: &OfficeState) -> Result<(), DatabaseError> {
    start_chat_recorder(state.history.clone(), state.events.clone())?;
    state.pm.start()?;

    Ok(())
}
