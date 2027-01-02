use std::collections::HashMap;

use super::said_text::SaidText;
use crate::auth::constants::FOUNDER_DESK_PREFIX;
use crate::events::chat_message_event::ChatMessageEvent;

/// What each session last said in its current turn, read back from the chat history after a restart,
/// by its desk id: the session's latest message in its conversation, unless the founder has written
/// there since. Without it, the session's next tool call would say its latest message again.
pub fn remember_said_texts(messages: &[ChatMessageEvent]) -> HashMap<String, SaidText> {
    let mut said = HashMap::new();
    for message in messages {
        let Some(conversation_id) = &message.conversation_id else {
            continue;
        };
        if message.actor_id.starts_with(FOUNDER_DESK_PREFIX) {
            said.remove(conversation_id);
        } else if &message.actor_id == conversation_id {
            said.insert(
                conversation_id.clone(),
                SaidText {
                    message_id: None,
                    text: message.text.clone(),
                },
            );
        }
    }

    said
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::remember_said_texts;
    use crate::activity::said_text::SaidText;
    use crate::events::chat_message_event::ChatMessageEvent;

    fn message(actor_id: &str, text: &str, conversation_id: Option<&str>) -> ChatMessageEvent {
        ChatMessageEvent {
            actor_id: actor_id.to_owned(),
            text: text.to_owned(),
            conversation_id: conversation_id.map(str::to_owned),
            image_ids: None,
        }
    }

    #[test]
    fn keeps_each_session_latest_message_of_its_current_turn_by_desk_and_nothing_of_pm_chat() {
        let said = remember_said_texts(&[
            message("founder", "Fix the labels", Some("session-464ad7ab")),
            message("session-464ad7ab", "Looking at them.", Some("session-464ad7ab")),
            message("session-464ad7ab", "Fixed.", Some("session-464ad7ab")),
            message("session-9f3c1e20", "Done.", Some("session-9f3c1e20")),
            message("founder-octocat", "Thanks, next one", Some("session-9f3c1e20")),
            message("pm-coordinator", "Morning", None),
        ]);

        assert_eq!(
            said,
            HashMap::from([(
                "session-464ad7ab".to_owned(),
                SaidText {
                    message_id: None,
                    text: "Fixed.".to_owned()
                }
            )])
        );
    }
}
