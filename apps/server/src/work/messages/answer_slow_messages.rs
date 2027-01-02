use super::answer_message::answer_message;
use super::give_up_after_some_tries::give_up_after_some_tries;
use super::owner_command::OwnerCommand;
use super::read_message::read_message;
use crate::work::flow::step_error::StepError;
use crate::work::service::work_service::WorkService;

/// Answers the plain messages that take a while: the rules, which go to the project's repository.
pub async fn answer_slow_messages(work: &WorkService) -> Result<(), StepError> {
    for message in work.tools.store.incoming()? {
        let Some(command) = read_message(&work.tools, &message).filter(OwnerCommand::is_slow) else {
            continue;
        };
        if let Err(error) = answer_message(work, &message, command).await {
            give_up_after_some_tries(work, std::slice::from_ref(&message), &error.to_string())?;
        }
    }

    Ok(())
}
