use crate::work::flow::work_tools::WorkTools;
use crate::work::tasks::feature_state::FeatureState;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::task_state::TaskState;

/// The owner's branch moved on and conflicts with what passed, so what passed can't be merged as it is.
/// The last feature is tested again, which settles the conflicts first. A feature under way does that
/// anyway.
pub fn reopen_for_conflicts(tools: &WorkTools, project: &str, feature_id: i64) -> rusqlite::Result<()> {
    let is_under_way = tools
        .store
        .features()?
        .iter()
        .any(|feature| feature.project == project && feature.state == FeatureState::Active);
    if is_under_way {
        return Ok(());
    }
    let test = tools
        .store
        .tasks()?
        .into_iter()
        .find(|task| task.feature_id == feature_id && task.kind == TaskKind::Test);
    let Some(test) = test else {
        return Ok(());
    };
    tools.store.change_task(test.id, |task| {
        task.start_testing_anew();
        task.state = TaskState::Waiting;
    })?;
    tools.store.change_feature(feature_id, |feature| {
        feature.state = FeatureState::Active;
        feature.passed_commit = None;
    })?;

    Ok(())
}
