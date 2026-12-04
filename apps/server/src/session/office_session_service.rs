use std::sync::{Mutex, PoisonError};

use serde_json::Value;
use tokio::sync::mpsc;

use super::exceptions::pm_session_ended::pm_session_ended;
use super::find_resumable_session::find_resumable_session;
use super::founder_message::FounderMessage;
use super::publish_founder_message::publish_founder_message;
use super::run_pm_session::run_pm_session;
use super::session_lead::SessionLead;
use super::session_role::SessionRole;
use super::session_tools::SessionTools;
use crate::claude::user_message::user_message;
use crate::exceptions::http_exception::HttpException;
use crate::messages::message_image::MessageImage;

/// PM's session, which every message not written to an agent goes to. It starts with the office,
/// resuming PM's session from before the last restart, and lives as long as the office does, so PM
/// keeps the conversation.
#[derive(Debug)]
pub struct OfficeSessionService {
    tools: SessionTools,
    role: SessionRole,
    lead: SessionLead,
    prompts: mpsc::UnboundedSender<Value>,
    waiting_prompts: Mutex<Option<mpsc::UnboundedReceiver<Value>>>,
}

impl OfficeSessionService {
    pub fn new(tools: SessionTools, role: SessionRole, coordinator: String) -> Self {
        let (prompts, waiting_prompts) = mpsc::unbounded_channel();

        Self {
            tools,
            role,
            lead: SessionLead {
                actor_id: coordinator,
                conversation_id: None,
            },
            prompts,
            waiting_prompts: Mutex::new(Some(waiting_prompts)),
        }
    }

    /// Starts PM's session once; the messages sent before it is up wait for it.
    pub fn start(&self) -> rusqlite::Result<()> {
        let Some(prompts) = self
            .waiting_prompts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        else {
            return Ok(());
        };
        let resume = find_resumable_session(
            self.tools.history.read_pm_session_id()?,
            &self.tools.workspace_root,
            &self.tools.agent_environment,
        );
        tokio::spawn(run_pm_session(
            self.tools.clone(),
            self.role.clone(),
            self.lead.clone(),
            resume,
            prompts,
        ));

        Ok(())
    }

    pub fn send(&self, founder_desk_id: &str, text: &str, images: &[MessageImage]) -> Result<(), HttpException> {
        if self.prompts.is_closed() {
            return Err(pm_session_ended());
        }
        publish_founder_message(
            &self.tools.events,
            &self.tools.images,
            &FounderMessage {
                founder_desk_id: founder_desk_id.to_owned(),
                text: text.to_owned(),
                images: images.to_vec(),
                conversation_id: None,
            },
        )?;

        self.prompts
            .send(user_message(text, images))
            .map_err(|_| pm_session_ended())
    }
}
