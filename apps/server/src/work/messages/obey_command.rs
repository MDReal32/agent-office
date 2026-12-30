use super::answer_about_server::answer_about_server;
use super::cancel_feature::cancel_feature;
use super::clean_discord_server::clean_discord_server;
use super::keep_rule::keep_rule;
use super::owner_command::OwnerCommand;
use super::pause_work::pause_work;
use super::place_work::place_work;
use super::read_status::read_status;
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
        OwnerCommand::Status(project) => read_status(work, project.as_deref()).await?,
        OwnerCommand::Details => tell_details(work, &message.place)?,
        OwnerCommand::Pause(target) => pause_work(work, target)?,
        OwnerCommand::Resume(target) => resume_work(work, target)?,
        OwnerCommand::Cancel(id) => cancel_feature(work, id)?,
        OwnerCommand::Place { target, place } => place_work(work, target, place)?,
        OwnerCommand::Rule { project, text } => keep_rule(&work.tools, project.as_deref(), &text).await?,
        OwnerCommand::ServerAnswer(choice) => answer_about_server(&work.tools, choice)?,
        OwnerCommand::CleanServer => clean_discord_server(&work.tools, message)?,
    };

    Ok(OwnerNote::reply(text))
}
