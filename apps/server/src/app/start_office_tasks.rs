use super::office_state::OfficeState;
use crate::database::database_error::DatabaseError;
use crate::hiring::check_hires::check_hires;
use crate::history::start_chat_recorder::start_chat_recorder;

/// Starts what runs beside the routes for as long as the office does: the chat's recorder, which
/// first brings the chat back, PM's session, and the check on the agents being hired.
pub fn start_office_tasks(state: &OfficeState) -> Result<(), DatabaseError> {
    start_chat_recorder(state.history.clone(), state.events.clone())?;
    state.pm.start();
    tokio::spawn(check_hires(state.hiring.clone()));

    Ok(())
}
