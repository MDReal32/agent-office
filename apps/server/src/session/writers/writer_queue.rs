use std::sync::Arc;

use tokio::sync::Mutex;

use super::describe_busy_actors::describe_busy_actors;
use super::describe_writer_wait::describe_writer_wait;
use crate::checkout::read_checkout_state::read_checkout_state;
use crate::events::chat_message_event::ChatMessageEvent;
use crate::events::office_event::OfficeEvent;
use crate::programs::program_runner::ProgramRunner;
use crate::session::agent_message::AgentMessage;
use crate::session::agent_message_delivery::AgentMessageDelivery;

/// Looks whether a writer's messages may start, and delivers them or says why they wait. Two writers
/// take turns looking, since the one let in first makes the office busy for the other.
#[derive(Debug)]
pub struct WriterQueue {
    pub writer_id: String,
    pub delivery: AgentMessageDelivery,
    pub programs: ProgramRunner,
    pub turn: Arc<Mutex<()>>,
}

impl WriterQueue {
    pub fn is_working(&self) -> bool {
        self.delivery.tools.events.work().is_working(&self.writer_id)
    }

    pub fn deliver(&self, message: &AgentMessage) {
        self.delivery.deliver(&self.writer_id, message);
    }

    /// Delivers the held messages in order when nothing is in their way, or answers what is.
    pub async fn try_to_deliver(&self, held: &mut Vec<AgentMessage>) -> Vec<String> {
        let _turn = self.turn.lock().await;
        let checkout = self.describe_checkout().await;
        let mut reasons = self.describe_busy_office();
        reasons.extend(checkout);
        if reasons.is_empty() {
            for message in held.drain(..) {
                self.deliver(&message);
            }
        }

        reasons
    }

    pub fn say_why_it_waits(&self, reasons: &[String]) {
        self.delivery
            .tools
            .events
            .publish(OfficeEvent::ChatMessage(ChatMessageEvent {
                actor_id: self.writer_id.clone(),
                text: describe_writer_wait(reasons),
                conversation_id: Some(self.writer_id.clone()),
                image_ids: None,
            }));
    }

    fn describe_busy_office(&self) -> Vec<String> {
        let tools = &self.delivery.tools;
        let busy = tools.events.work().busy_actors(&self.writer_id);

        describe_busy_actors(&busy, &tools.floor_plan.current().occupants)
    }

    async fn describe_checkout(&self) -> Vec<String> {
        match read_checkout_state(&self.programs, &self.delivery.tools.workspace_root).await {
            Ok(reasons) => reasons,
            Err(error) => {
                tracing::warn!(%error, writer_id = self.writer_id, "the checkout's state could not be read");
                vec!["the checkout's state could not be read".to_owned()]
            }
        }
    }
}
