use super::agent_draft_author::AgentDraftAuthor;
use super::agent_draft_message::AgentDraftMessage;

pub fn describe_draft_message(message: &AgentDraftMessage) -> String {
    let author = match message.author {
        AgentDraftAuthor::Founder => "Founder",
        AgentDraftAuthor::Claude => "You",
    };

    format!("{author}: {}", message.text.trim())
}
