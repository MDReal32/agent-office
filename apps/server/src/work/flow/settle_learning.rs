use super::apply_learning::apply_learning;
use super::step_error::StepError;
use super::step_scope::StepScope;
use crate::work::preparation::note_prepared::note_prepared;
use crate::work::tasks::task_phase::TaskPhase;

/// Keeps what a task learned of its project, which is prepared with that, and goes on to its plan.
pub async fn settle_learning(step: &StepScope<'_>) -> Result<(), StepError> {
    let change = apply_learning(step.repository, step.read_report()?).await?;
    if change.is_any() {
        step.report_to_thread(&change.describe());
    }
    note_prepared(step.tools, &step.task.project, change.describe())?;
    step.tools
        .change_running(step.task.id, |task| task.enter(TaskPhase::Plan))?;

    Ok(())
}
