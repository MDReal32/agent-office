use super::choose_project::choose_project;
use super::constants::{HELP, TASK_OPENINGS};
use crate::work::owner::owner_note::OwnerNote;
use crate::work::service::describe_time::describe_time;
use crate::work::service::work_service::WorkService;
use crate::work::store::incoming_message::IncomingMessage;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::text::shorten::shorten;

const REQUEST_LENGTH: usize = 80;

/// Queues what the owner asks for, and says as what, for which project and when it starts. Its plan
/// and progress are written into the same message later.
pub fn take_new_task(
    work: &WorkService,
    message: &IncomingMessage,
    project: Option<&str>,
    text: &str,
) -> rusqlite::Result<OwnerNote> {
    let tools = &work.tools;
    let Some((project, is_guess)) = choose_project(tools, project, &message.text)?.filter(|_| !text.trim().is_empty())
    else {
        return Ok(OwnerNote::reply(HELP));
    };
    let current = tools
        .store
        .features()?
        .into_iter()
        .find(|feature| feature.project == project && feature.state == FeatureState::Active);
    let feature = tools
        .store
        .add_feature_from(message.id, Feature::new(&project, text.trim()))?;
    work.wake.notify_one();

    let id = feature.id;
    let opening = TASK_OPENINGS[usize::try_from(id).unwrap_or_default() % TASK_OPENINGS.len()];
    let what = format!("“{}” is #{id} for {project}.", shorten(text, REQUEST_LENGTH));
    let guess = if is_guess {
        format!(
            " You didn't say which project, so I guessed. Wrong one? Say “cancel #{id}” and send it again as “project: what you want”."
        )
    } else {
        String::new()
    };
    let start = if work.is_paused()? {
        "We're paused, so I start when you say “resume”.".to_owned()
    } else if tools.usage.allowance().is_limited() {
        let when = tools.usage.resume_time().map_or_else(
            || "when it's free again".to_owned(),
            |time| describe_time(time, &tools.company_time()),
        );
        format!("Our Claude limit is used up for now, so I start {when}.")
    } else if let Some(current) = current {
        format!("I start it right after “{}”.", current.title)
    } else {
        "I'm planning it now, and the plan will show up here.".to_owned()
    };

    Ok(OwnerNote {
        feature_id: Some(id),
        ..OwnerNote::reply(format!("{opening} {what}{guess} {start}"))
    })
}
