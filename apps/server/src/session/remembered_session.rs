use std::path::Path;

use super::find_resumable_session::find_resumable_session;
use super::session_lead::SessionLead;
use super::writers::follow_links::follow_links;
use crate::claude::copy_session::copy_session;
use crate::history::office_history_service::OfficeHistoryService;
use crate::settings::environment::Environment;

/// The Claude Code session a lead last talked in, saved in the database whenever it changes, so the
/// lead's next process resumes it, after a restart of the office too.
#[derive(Debug)]
pub struct RememberedSession {
    history: OfficeHistoryService,
    lead: SessionLead,
    session_id: Option<String>,
}

impl RememberedSession {
    pub fn read(history: OfficeHistoryService, lead: SessionLead) -> Self {
        let saved = match &lead.conversation_id {
            Some(agent_id) => history.read_agent_session_id(agent_id),
            None => history.read_pm_session_id(),
        };
        let session_id = saved.unwrap_or_else(|error| {
            tracing::error!(%error, lead = lead.actor_id, "the last session's id could not be read");
            None
        });

        Self {
            history,
            lead,
            session_id,
        }
    }

    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }

    pub fn find_resumable(&self, workspace_root: &Path, agent_environment: &Environment) -> Option<String> {
        find_resumable_session(self.session_id.clone(), workspace_root, agent_environment)
    }

    /// Gives the folder the lead works in now the conversation it had in the one before, which may be out of
    /// the office by now.
    pub fn take_along(&self, from: &Path, to: &Path, agent_environment: &Environment) {
        let Some(session_id) = &self.session_id else {
            return;
        };
        if let Err(error) = copy_session(session_id, &follow_links(from), to, agent_environment) {
            tracing::warn!(%error, lead = self.lead.actor_id, "the conversation can't be taken along, so a new one starts");
        }
    }

    pub fn remember(&mut self, session_id: &str) {
        if self.session_id.as_deref() == Some(session_id) {
            return;
        }
        self.session_id = Some(session_id.to_owned());
        let saved = match &self.lead.conversation_id {
            Some(agent_id) => self.history.write_agent_session_id(agent_id, session_id),
            None => self.history.write_pm_session_id(session_id),
        };
        if let Err(error) = saved {
            tracing::error!(%error, lead = self.lead.actor_id, "the session's id could not be saved");
        }
    }
}
