use super::choose_project::choose_project;
use super::constants::{HELP, TASK_OPENINGS};
use super::queue_feature::queue_feature;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::work_service::WorkService;
use crate::work::store::incoming_message::IncomingMessage;

/// Takes on what the owner asks for in plain form. Its plan and progress are written into the same
/// message in Discord later.
pub fn take_new_task(
    work: &WorkService,
    message: &IncomingMessage,
    project: Option<&str>,
    text: &str,
) -> rusqlite::Result<OwnerNote> {
    let chosen = choose_project(&work.tools, project, &message.text)?.filter(|_| !text.trim().is_empty());
    let Some((project, is_guess)) = chosen else {
        return Ok(OwnerNote::reply(HELP));
    };
    let feature = queue_feature(work, Some(message.id), (&project, is_guess), text)?;
    let opening = TASK_OPENINGS[usize::try_from(feature.id).unwrap_or_default() % TASK_OPENINGS.len()];

    Ok(OwnerNote {
        feature_ids: vec![feature.id],
        ..OwnerNote::reply(format!("{opening} {}", feature.facts))
    })
}
