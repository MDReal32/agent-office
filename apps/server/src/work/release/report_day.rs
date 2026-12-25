use super::describe_progress::describe_progress;
use super::release_record::ReleaseRecord;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::tasks::feature::Feature;
use crate::work::tasks::feature_state::FeatureState;

/// What the owner hears of a project at the end of the day, or None when there is nothing to say.
pub fn report_day(
    tools: &WorkTools,
    project: &str,
    release: &Result<Option<ReleaseRecord>, StepError>,
) -> rusqlite::Result<Option<String>> {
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
                "#{} {}: {}",
                feature.id,
                feature.title,
                describe_progress(feature, &tasks)
            )
        })
        .collect();
    if let Ok(Some(release)) = release {
        let titles: Vec<&str> = own(&[FeatureState::Released])
            .iter()
            .map(|feature| feature.title.as_str())
            .collect();
        let rest = if unfinished.is_empty() {
            String::new()
        } else {
            format!("\nNot in it yet:\n{}", unfinished.join("\n"))
        };
        return Ok(Some(format!(
            "{project} is ready to release: {}\n{}{rest}",
            titles.join(", "),
            release.pull_request_url
        )));
    }
    if let Err(error) = release {
        return Ok(Some(format!(
            "{project} isn't ready to release today: its pull request can't be opened. {error}"
        )));
    }
    if unfinished.is_empty() {
        return Ok(None);
    }

    Ok(Some(format!(
        "{project} isn't ready to release today.\n{}",
        unfinished.join("\n")
    )))
}
