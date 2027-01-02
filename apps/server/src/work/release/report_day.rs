use super::describe_progress::describe_progress;
use super::release_record::ReleaseRecord;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::owner::owner_note::OwnerNote;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;

/// What the owner hears of a project at the end of the day, or None when there is nothing to say.
pub fn report_day(
    tools: &WorkTools,
    project: &str,
    release: &Result<Option<ReleaseRecord>, StepError>,
) -> rusqlite::Result<Option<OwnerNote>> {
    let features = tools.store.features()?;
    let tasks = tools.store.tasks()?;
    let own = |states: &'static [FeatureState]| -> Vec<&Feature> {
        features
            .iter()
            .filter(|feature| feature.project == project && states.contains(&feature.state))
            .collect()
    };
    let unfinished: Vec<String> = own(&[FeatureState::Active, FeatureState::Queued, FeatureState::Parked])
        .into_iter()
        .map(|feature| {
            format!(
                "- {} (#{}): {}",
                feature.title,
                feature.id,
                describe_progress(feature, &tasks)
            )
        })
        .collect();
    let topic = format!("release-{project}");
    if let Ok(Some(release)) = release {
        let titles: Vec<&str> = own(&[FeatureState::Released])
            .iter()
            .map(|feature| feature.title.as_str())
            .collect();
        let rest = if unfinished.is_empty() {
            String::new()
        } else {
            format!("\n\nNot in it yet:\n{}", unfinished.join("\n"))
        };
        let text = format!(
            "The {project} release is ready 🎉 In it: {}.\nMerge it when you like it: {}{rest}",
            titles.join(", "),
            release.pull_request_url
        );
        return Ok(Some(OwnerNote::release(&topic, text).about(project)));
    }
    if let Err(error) = release {
        let text = format!("No {project} release today, sorry. I can't open its pull request: {error}");
        return Ok(Some(OwnerNote::news(&topic, text).about(project)));
    }
    if unfinished.is_empty() {
        return Ok(None);
    }
    let text = format!("No {project} release today, it's not ready:\n{}", unfinished.join("\n"));

    Ok(Some(OwnerNote::news(&topic, text).about(project)))
}
