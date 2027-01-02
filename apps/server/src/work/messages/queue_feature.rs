use super::constants::MESSAGE_QUOTE_LENGTH;
use super::queued_feature::QueuedFeature;
use crate::work::projects::note_messaged::note_messaged;
use crate::work::service::describe_time::describe_time;
use crate::work::service::work_service::WorkService;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::text::shorten::shorten;
use crate::work::usage::allowance::Allowance;

/// Queues what the owner asks for in `project`, which may be a guess, together with putting away the
/// message that asked for it, and says as what it is queued and when it starts.
pub fn queue_feature(
    work: &WorkService,
    message_id: Option<i64>,
    (project, is_guess): (&str, bool),
    text: &str,
) -> rusqlite::Result<QueuedFeature> {
    let tools = &work.tools;
    let current = tools
        .store
        .features()?
        .into_iter()
        .find(|feature| feature.project == project && feature.state == FeatureState::Active);
    let feature = Feature::new(project, text.trim());
    let feature = match message_id {
        Some(message_id) => tools.store.add_feature_from(message_id, feature)?,
        None => tools.store.add_feature(feature)?,
    };
    note_messaged(&tools.store, project)?;
    work.wake.notify_one();

    let id = feature.id;
    let what = format!("“{}” is #{id} for {project}.", shorten(text, MESSAGE_QUOTE_LENGTH));
    let guess = if is_guess {
        format!(
            " You didn't say which project, so I guessed. Wrong one? Say “cancel #{id}” and send it again as “project: what you want”."
        )
    } else {
        String::new()
    };
    let allowance = tools.usage.allowance();
    let start = if work.is_paused()? {
        "We're paused, so I start when you say “resume”.".to_owned()
    } else if work.project_queues()?.is_paused(project) {
        format!("{project} is on hold, so I start when you say “{project}: resume”.")
    } else if allowance.is_limited() || allowance == Allowance::NoNewJobs {
        let when = tools.usage.new_jobs_time().map_or_else(
            || "when it's free again".to_owned(),
            |time| describe_time(time, &tools.company_time()),
        );
        let why = if allowance.is_limited() {
            "Our Claude limit is used up for now"
        } else {
            "We're close to our Claude limit and only finish what we began"
        };
        format!("{why}, so the office starts it {when}.")
    } else if let Some(current) = current {
        format!("I start it right after “{}”.", current.title)
    } else {
        "I'm planning it now.".to_owned()
    };

    Ok(QueuedFeature {
        id,
        facts: format!("{what}{guess} {start}"),
    })
}
