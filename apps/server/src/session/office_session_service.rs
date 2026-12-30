use std::sync::{Arc, Mutex, PoisonError};

use serde_json::Value;
use tokio::sync::mpsc;

use super::constants::{ANSWER_LIMIT, SESSION_ENDED};
use super::coordinator_turns::CoordinatorTurns;
use super::exceptions::pm_session_ended::pm_session_ended;
use super::founder_message::FounderMessage;
use super::lead_seats::LeadSeats;
use super::publish_founder_message::publish_founder_message;
use super::run_pm_session::run_pm_session;
use super::session_lead::SessionLead;
use super::session_tools::SessionTools;
use super::turn_end::TurnEnd;
use crate::claude::user_message::user_message;
use crate::exceptions::http_exception::HttpException;
use crate::mcp::mcp_server::McpServer;
use crate::messages::message_image::MessageImage;

/// PM's session, which every message not written to an agent goes to. Its first message resumes PM's
/// session from before the last restart, so PM keeps the conversation. In an office home the coordinator of
/// each repository has one too, which only the master coordinator talks in.
#[derive(Debug)]
pub struct OfficeSessionService {
    tools: SessionTools,
    seats: Arc<LeadSeats>,
    lead: SessionLead,
    own_tools: Vec<Arc<dyn McpServer>>,
    pub turns: Arc<CoordinatorTurns>,
    prompts: mpsc::UnboundedSender<Value>,
    waiting_prompts: Mutex<Option<mpsc::UnboundedReceiver<Value>>>,
}

impl OfficeSessionService {
    /// `own_tools` are the ones only the coordinator gets, and `turns` is shared with them.
    pub fn new(
        tools: SessionTools,
        seats: Arc<LeadSeats>,
        lead: SessionLead,
        own_tools: Vec<Arc<dyn McpServer>>,
        turns: Arc<CoordinatorTurns>,
    ) -> Self {
        let (prompts, waiting_prompts) = mpsc::unbounded_channel();

        Self {
            tools,
            seats,
            lead,
            own_tools,
            turns,
            prompts,
            waiting_prompts: Mutex::new(Some(waiting_prompts)),
        }
    }

    /// Opens PM's session once, to the messages sent before now too.
    pub fn start(&self) {
        let Some(prompts) = self
            .waiting_prompts
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
        else {
            return;
        };
        tokio::spawn(run_pm_session(
            self.tools.clone(),
            self.seats.subscribe(),
            self.lead.clone(),
            self.own_tools.clone(),
            self.turns.clone(),
            prompts,
        ));
    }

    /// Hands PM a message of somebody's, whose answer shows up in the chat alone. A PM with tools of
    /// its own takes one message per turn, so nobody's words pass for the owner's.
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
        let prompt = user_message(text, images);
        if self.own_tools.is_empty() {
            return self.prompts.send(prompt).map_err(|_| pm_session_ended());
        }
        let (turns, prompts) = (self.turns.clone(), self.prompts.clone());
        tokio::spawn(async move {
            let _turn = turns.wait_for_turn().await;
            turns.note_other();
            if prompts.send(prompt).is_err() {
                tracing::warn!("the coordinator's session ended before a message reached it");
            }
        });

        Ok(())
    }

    /// Asks PM something for the owner, whose words are in the chat already, and waits for the turn's
    /// closing text.
    pub async fn ask(&self, text: &str, images: &[MessageImage]) -> TurnEnd {
        let answer = async {
            let end = {
                let _turn = self.turns.wait_for_turn().await;
                let end = self.turns.note_owner();
                self.prompts
                    .send(user_message(text, images))
                    .map_err(|_| SESSION_ENDED.to_owned())?;
                end
            };

            end.await.unwrap_or_else(|_| Err(SESSION_ENDED.to_owned()))
        };

        tokio::time::timeout(ANSWER_LIMIT, answer)
            .await
            .unwrap_or_else(|_| Err("it took too long".to_owned()))
    }
}
