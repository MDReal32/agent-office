use crate::work::flow::change_brain::change_brain;
use crate::work::flow::step_error::StepError;
use crate::work::flow::work_tools::WorkTools;
use crate::work::tasks::decision::Decision;

/// Writes what a discussion came to into the project's brain, and with its feature for the release.
pub async fn keep_decision(
    tools: &WorkTools,
    project: &str,
    feature_id: i64,
    decision: &Decision,
) -> Result<(), StepError> {
    if let Some(repository) = tools.repositories.get(project) {
        let today = tools.today();
        change_brain(repository, "docs: note what a discussion came to", |brain| {
            brain.add_decision(&today, decision);
        })
        .await?;
    }
    tools.store.change_feature(feature_id, |feature| {
        if !feature.decisions.contains(decision) {
            feature.decisions.push(decision.clone());
        }
    })?;

    Ok(())
}
