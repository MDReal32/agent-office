use super::cancel_feature::cancel_feature;
use super::constants::STATUS_READING_TIMEOUT;
use super::describe_status::describe_status;
use super::keep_rule::keep_rule;
use super::owner_command::OwnerCommand;
use super::pause_work::pause_work;
use super::place_feature::place_feature;
use super::resume_work::resume_work;
use super::take_new_task::take_new_task;
use super::tell_details::tell_details;
use crate::work::flow::step_error::StepError;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::work_service::WorkService;
use crate::work::store::incoming_message::IncomingMessage;

/// Does what the owner wants, and answers what to tell them.
pub async fn obey_command(
    work: &WorkService,
    message: &IncomingMessage,
    command: OwnerCommand,
) -> Result<OwnerNote, StepError> {
    let text = match command {
        OwnerCommand::NewTask { project, text } => {
            return Ok(take_new_task(work, message, project.as_deref(), &text)?);
        }
        OwnerCommand::Status => {
            if tokio::time::timeout(STATUS_READING_TIMEOUT, work.tools.usage.refresh())
                .await
                .is_err()
            {
                tracing::warn!("the plan's usage took too long to read for a status");
            }
            describe_status(work)?
        }
        OwnerCommand::Details => tell_details(work)?,
        OwnerCommand::Pause(id) => pause_work(work, id)?,
        OwnerCommand::Resume(id) => resume_work(work, id)?,
        OwnerCommand::Cancel(id) => cancel_feature(work, id)?,
        OwnerCommand::Place { id, place } => place_feature(work, id, place)?,
        OwnerCommand::Rule { project, text } => keep_rule(&work.tools, project.as_deref(), &text).await?,
        OwnerCommand::Reply(text) => text,
    };

    Ok(OwnerNote::reply(text))
}
