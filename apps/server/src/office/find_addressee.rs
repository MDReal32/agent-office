use super::exceptions::conversation_not_writable::conversation_not_writable;
use crate::exceptions::http_exception::HttpException;
use crate::session::find_mentioned_agent::find_mentioned_agent;

/// Who a founder's message is for: the agent whose conversation it was written in, or, written to
/// PM, the agent it addresses with `@<agent>`, or PM, None. A conversation the office can't write
/// to, such as a Claude Code session's outside it, is refused.
pub fn find_addressee(
    conversation_id: Option<&str>,
    text: &str,
    agent_ids: &[String],
) -> Result<Option<String>, HttpException> {
    let Some(conversation_id) = conversation_id else {
        return Ok(find_mentioned_agent(text, agent_ids));
    };
    if !agent_ids.iter().any(|agent_id| agent_id == conversation_id) {
        return Err(conversation_not_writable(conversation_id));
    }

    Ok(Some(conversation_id.to_owned()))
}
