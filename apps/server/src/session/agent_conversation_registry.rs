use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use serde_json::Value;
use tokio::sync::mpsc;

/// The agents' open conversations: where each takes its next prompt.
#[derive(Debug, Default)]
pub struct AgentConversationRegistry {
    conversations: Mutex<HashMap<String, mpsc::UnboundedSender<Value>>>,
}

impl AgentConversationRegistry {
    /// Gives the agent's open conversation the prompt, or opens a new one with `start`, which takes
    /// the new conversation's prompts, the prompt already waiting among them.
    pub fn send_or_start(
        &self,
        agent_id: &str,
        prompt: Value,
        start: impl FnOnce(mpsc::UnboundedReceiver<Value>, mpsc::UnboundedSender<Value>),
    ) {
        let mut conversations = self.lock();
        let prompt = match conversations
            .get(agent_id)
            .map(|conversation| conversation.send(prompt.clone()))
        {
            Some(Ok(())) => return,
            Some(Err(mpsc::error::SendError(unsent))) => unsent,
            None => prompt,
        };
        let (conversation, prompts) = mpsc::unbounded_channel();
        if conversation.send(prompt).is_err() {
            tracing::error!(agent_id, "a new conversation refused its first prompt");
            return;
        }
        conversations.insert(agent_id.to_owned(), conversation.clone());
        start(prompts, conversation);
    }

    /// Forgets the agent's conversation once it has ended, unless a newer one took its place.
    pub fn forget(&self, agent_id: &str, ended: &mpsc::UnboundedSender<Value>) {
        let mut conversations = self.lock();
        if conversations
            .get(agent_id)
            .is_some_and(|conversation| conversation.same_channel(ended))
        {
            conversations.remove(agent_id);
        }
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, mpsc::UnboundedSender<Value>>> {
        self.conversations.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
