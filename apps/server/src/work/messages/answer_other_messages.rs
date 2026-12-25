use super::answer_message::answer_message;
use super::constants::{KEPT_MESSAGE, MESSAGE_TRIES, UNDERSTANDING_TRIES};
use super::owner_command::OwnerCommand;
use super::read_command::read_command;
use super::understand_message::understand_message;
use crate::work::flow::step_error::StepError;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::work_service::WorkService;
use crate::work::store::incoming_message::IncomingMessage;
use crate::work::text::shorten::shorten;

const QUOTE_LENGTH: usize = 80;

/// Answers the messages that take a while: the rules, which go to the project's repository, and what
/// only a model understands, which waits while the plan's limits allow no new work.
pub async fn answer_other_messages(work: &WorkService) -> Result<(), StepError> {
    for message in work.tools.store.incoming()? {
        let command = read_command(&message.text, &work.tools.config.projects);
        if command.as_ref().is_some_and(|command| !command.is_slow()) {
            continue;
        }
        if command.is_none() && !may_ask_a_model(work, &message).await? {
            continue;
        }
        if let Err(error) = answer(work, &message, command).await {
            give_up_after_some_tries(work, &message, &error)?;
        }
    }

    Ok(())
}

async fn answer(work: &WorkService, message: &IncomingMessage, command: Option<OwnerCommand>) -> Result<(), StepError> {
    let command = match command {
        Some(command) => command,
        None => understand_message(work, &message.text).await?,
    };

    answer_message(work, message, command).await
}

async fn may_ask_a_model(work: &WorkService, message: &IncomingMessage) -> rusqlite::Result<bool> {
    let tools = &work.tools;
    tools.usage.refresh().await;
    if tools.usage.allowance().may_start() {
        return Ok(true);
    }
    let last_kept: i64 = tools.store.value(KEPT_MESSAGE)?.unwrap_or_default();
    if message.id > last_kept {
        tools.store.set_value(KEPT_MESSAGE, &message.id)?;
        tools.tell_owner(OwnerNote::reply(format!(
            "I have to think about “{}”, and our Claude limit is used up for now. I'll answer as soon as I can. “status”, “pause” and “project: what you want” work right away.",
            shorten(&message.text, QUOTE_LENGTH)
        )));
    }

    Ok(false)
}

fn give_up_after_some_tries(work: &WorkService, message: &IncomingMessage, error: &StepError) -> rusqlite::Result<()> {
    let store = &work.tools.store;
    tracing::warn!(%error, "a message of the owner's can't be answered yet");
    let (id, tries): (i64, u32) = store.value(MESSAGE_TRIES)?.unwrap_or_default();
    let tries = if id == message.id { tries + 1 } else { 1 };
    store.set_value(MESSAGE_TRIES, &(message.id, tries))?;
    if tries < UNDERSTANDING_TRIES {
        return Ok(());
    }
    store.finish_incoming(message.id)?;
    work.tools.tell_owner(OwnerNote::reply(format!(
        "Sorry, I couldn't do anything with “{}”: {error}. Can you say it another way?",
        shorten(&message.text, QUOTE_LENGTH)
    )));

    Ok(())
}
