use super::choose_project::choose_project;
use super::constants::HELP;
use crate::work::service::work_service::WorkService;
use crate::work::store::incoming_message::IncomingMessage;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;

/// Queues what the owner asks for, and says as what and for which project.
pub fn take_new_task(
    work: &WorkService,
    message: &IncomingMessage,
    project: Option<&str>,
    text: &str,
) -> rusqlite::Result<String> {
    let tools = &work.tools;
    let Some((project, is_guess)) = choose_project(tools, project, &message.text)?.filter(|_| !text.trim().is_empty())
    else {
        return Ok(HELP.to_owned());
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

    let guess = if is_guess {
        format!(
            " You didn't name the project, so I took the most likely one; if it's another, say “cancel #{}” and send it again as “project: what you want”.",
            feature.id
        )
    } else {
        String::new()
    };
    let start = if work.is_paused()? {
        " It starts once you say “resume”.".to_owned()
    } else if tools.usage.allowance().is_limited() {
        " It starts when the plan's limits allow.".to_owned()
    } else if let Some(current) = current {
        format!(" It starts after #{} {}.", current.id, current.title)
    } else {
        " I send the plan in a line once it is made.".to_owned()
    };

    Ok(format!("Taken as #{} for {project}.{guess}{start}", feature.id))
}
