use super::office_state::OfficeState;
use super::start_updates::start_updates;
use crate::activity::end_silent_sessions::end_silent_sessions;
use crate::database::database_error::DatabaseError;
use crate::floor_plan::follow_workspace::follow_workspace;
use crate::hiring::check_hires::check_hires;
use crate::history::start_chat_recorder::start_chat_recorder;
use crate::work::discord::start_discord::start_discord;
use crate::work::messages::attend_messages::attend_messages;
use crate::work::production::watch_production::watch_production;

/// Starts what runs beside the routes for as long as the office does: the chat's recorder, which
/// first brings the chat back, PM's session, the look at the workspace's
/// rooms and agents, the check on the agents being hired, the one on
/// sessions outside the office that went silent, the company briefs' unfinished studies, and the office's own work, when it has a
/// project, with its updates.
pub fn start_office_tasks(state: &OfficeState) -> Result<(), DatabaseError> {
    start_chat_recorder(state.history.clone(), state.events.clone())?;
    state.pm.start();
    state.brief.resume_studies()?;
    tokio::spawn(follow_workspace(state.hiring.floor_plan_loader.clone()));
    tokio::spawn(check_hires(state.hiring.clone()));
    tokio::spawn(end_silent_sessions(state.activity.clone()));
    if !state.work.tools.projects().configs.is_empty() {
        if state.settings.discord.is_some() {
            state.work.tools.chat.join_discord();
        }
        tokio::spawn(state.work.clone().run());
        tokio::spawn(attend_messages(state.work.clone(), state.pm.clone()));
        tokio::spawn(watch_production(state.work.clone()));
        tokio::spawn(start_discord(state.work.clone(), state.settings.discord.clone()));
        if let Some(updates) = &state.updates {
            start_updates(state, updates);
        }
    }

    Ok(())
}
