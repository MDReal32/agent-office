use super::answer_messages::answer_messages;
use super::give_up_after_some_tries::give_up_after_some_tries;
use super::group_by_place::group_by_place;
use super::is_connect_command::is_connect_command;
use super::is_disconnect_command::is_disconnect_command;
use super::may_ask_a_model::may_ask_a_model;
use super::read_message::read_message;
use crate::session::office_session_service::OfficeSessionService;
use crate::work::chat::read_chat_images::read_chat_images;
use crate::work::flow::step_error::StepError;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::work_service::WorkService;
use crate::work::store::incoming_message::IncomingMessage;

/// What the owner reads when the coordinator took a task on and then broke off.
const UNFINISHED_ANSWER: &str = "I took that on, but I got cut off before I could say more.";

const NO_WORDS: &str = "Okay 👍";

/// Hands the coordinator everything only it can answer, each place's messages as one. They are put away
/// with the answer, so an office that stops in between asks again. A command to connect a repository to a home,
/// or to disconnect one from it, is one short turn the owner waits for at the page, so it goes first and
/// whatever the office's stops are.
pub async fn ask_coordinator(work: &WorkService, pm: &OfficeSessionService) -> Result<(), StepError> {
    pm.turns.wait_until_free().await;
    let mut messages = work.tools.store.incoming()?;
    messages.retain(|message| read_message(&work.tools, message).is_none());
    let is_of_home = !work.tools.projects().offices.is_empty();
    let (commands, others): (Vec<_>, Vec<_>) = messages.into_iter().partition(|message| {
        is_of_home
            && message.image_ids.is_empty()
            && (is_connect_command(&message.text) || is_disconnect_command(&message.text))
    });
    for group in group_by_place(commands) {
        if !ask_about(work, pm, &group).await? {
            return Ok(());
        }
    }
    for group in group_by_place(others) {
        if !may_ask_a_model(work, &group).await? || !ask_about(work, pm, &group).await? {
            return Ok(());
        }
    }

    Ok(())
}

/// Answers whether the messages were answered. When not, the others wait too.
async fn ask_about(
    work: &WorkService,
    pm: &OfficeSessionService,
    messages: &[IncomingMessage],
) -> Result<bool, StepError> {
    pm.turns.wait_until_free().await;
    let tools = &work.tools;
    let _answering = tools.presence.answer();
    let texts: Vec<&str> = messages.iter().map(|message| message.text.trim()).collect();
    let image_ids: Vec<String> = messages.iter().flat_map(|message| message.image_ids.clone()).collect();
    let images = read_chat_images(&tools.chat, &image_ids).map_err(|error| StepError::Unavailable(error.message))?;

    let place = messages
        .first()
        .map(|message| message.place.clone())
        .unwrap_or_default();
    let mark = place
        .project()
        .map(|project| format!("[{project}] "))
        .unwrap_or_default();
    tools.chat.talk_in(place);
    let answer = pm.ask(format!("{mark}{}", texts.join("\n\n")).trim(), &images).await;
    let feature_ids = tools.chat.take_new_features();
    let (text, in_chat) = match answer {
        Ok(text) if !text.trim().is_empty() => (text, true),
        Ok(_) => (NO_WORDS.to_owned(), false),
        Err(error) if feature_ids.is_empty() => {
            give_up_after_some_tries(work, messages, &error)?;
            return Ok(false);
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
    tools.tell_owner(answer_messages(reply, messages));
    for message in messages {
        tools.store.finish_incoming(message.id)?;
    }

    Ok(true)
}
