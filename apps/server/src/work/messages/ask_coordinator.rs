use super::give_up_after_some_tries::give_up_after_some_tries;
use super::may_ask_a_model::may_ask_a_model;
use super::quote_messages::quote_messages;
use super::read_message::read_message;
use crate::session::office_session_service::OfficeSessionService;
use crate::work::chat::read_chat_images::read_chat_images;
use crate::work::flow::step_error::StepError;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::work_service::WorkService;

/// What the owner reads when the coordinator took a task on and then broke off.
const UNFINISHED_ANSWER: &str = "I took that on, but I got cut off before I could say more.";

const NO_WORDS: &str = "Okay 👍";

/// Hands the coordinator everything only it can answer, as one message. They are put away with the
/// answer, so an office that stops in between asks again.
pub async fn ask_coordinator(work: &WorkService, pm: &OfficeSessionService) -> Result<(), StepError> {
    pm.turns.wait_until_free().await;
    let tools = &work.tools;
    let mut messages = tools.store.incoming()?;
    messages.retain(|message| read_message(tools, message).is_none());
    if messages.is_empty() || !may_ask_a_model(work, &messages).await? {
        return Ok(());
    }
    let _answering = tools.presence.answer();
    let texts: Vec<&str> = messages.iter().map(|message| message.text.trim()).collect();
    let image_ids: Vec<String> = messages.iter().flat_map(|message| message.image_ids.clone()).collect();
    let images = read_chat_images(&tools.chat, &image_ids).map_err(|error| StepError::Unavailable(error.message))?;

    let answer = pm.ask(texts.join("\n\n").trim(), &images).await;
    let feature_ids = tools.chat.take_new_features();
    let (text, in_chat) = match answer {
        Ok(text) if !text.trim().is_empty() => (text, true),
        Ok(_) => (NO_WORDS.to_owned(), false),
        Err(error) if feature_ids.is_empty() => {
            return Ok(give_up_after_some_tries(work, &messages, &error)?);
        }
        Err(error) => {
            tracing::warn!(error, "the coordinator broke off after it took a task on");
            (UNFINISHED_ANSWER.to_owned(), false)
        }
    };
    let reply = OwnerNote {
        in_chat,
        feature_ids,
        ..OwnerNote::reply(text)
    };
    tools.tell_owner(quote_messages(reply, &messages));
    for message in &messages {
        tools.store.finish_incoming(message.id)?;
    }

    Ok(())
}
