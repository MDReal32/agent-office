use std::path::Path;

use super::office_state::OfficeState;
use super::start_updates::start_updates;
use crate::activity::end_silent_sessions::end_silent_sessions;
use crate::database::database_error::DatabaseError;
use crate::floor_plan::follow_workspace::follow_workspace;
use crate::hiring::check_hires::check_hires;
use crate::history::start_chat_recorder::start_chat_recorder;
use crate::work::discord::bot_token::forget_taken_bot::forget_taken_bot;
use crate::work::discord::constants::DISCORD_API;
use crate::work::discord::start_discord::start_discord;
use crate::work::messages::attend_messages::attend_messages;
use crate::work::production::watch_production::watch_production;

/// Starts what runs beside the routes for as long as the office does: the chat's recorder, which
/// first brings the chat back, PM's session, the look at the workspace's
/// rooms and agents, the check on the agents being hired, the one on
/// sessions outside the office that went silent, the company briefs' unfinished studies, and the office's own work, when it has a
/// project or is an office home, with its updates.
/// `home` is the person's home folder.
pub fn start_office_tasks(state: &OfficeState, home: &Path) -> Result<(), DatabaseError> {
    start_chat_recorder(state.history.clone(), state.events.clone())?;
    state.pm.start();
    state.brief.resume_studies()?;
    tokio::spawn(follow_workspace(state.hiring.floor_plan_loader.clone()));
    tokio::spawn(check_hires(state.hiring.clone()));
    tokio::spawn(end_silent_sessions(state.activity.clone()));
    if state.work.tools.has_work() {
        if let Some(discord) = &state.settings.discord {
            state.work.tools.chat.join_discord(&discord.server_id);
        }
        forget_taken_bot(&state.work.tools)?;
        tokio::spawn(state.work.clone().run());
        tokio::spawn(attend_messages(state.work.clone(), state.pm.clone()));
        tokio::spawn(watch_production(state.work.clone()));
        tokio::spawn(start_discord(
            state.work.clone(),
            state.settings.discord.clone(),
            DISCORD_API,
            home.to_path_buf(),
        ));
        if let Some(updates) = &state.updates {
            start_updates(state, updates);
        }
    }

    Ok(())
}
