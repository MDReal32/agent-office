use super::step_error::StepError;
use super::work_tools::WorkTools;
use crate::work::tasks::task_kind::TaskKind;
use crate::work::tasks::work_task::WorkTask;

/// Has a builder settle the owner's changes with the office's before the feature is tested again. What
/// conflicts is told to the builder when it starts, as it is then.
pub fn add_merge_task(tools: &WorkTools, test: &WorkTask) -> Result<(), StepError> {
    let merge = WorkTask {
        description: "The owner's branch and the office's work changed the same places. Settle them, and make sure both still work.".to_owned(),
        acceptance: vec!["What the owner merged still works, and so does what the office built.".to_owned()],
        is_bug: true,
        priority: test.priority,
        ..WorkTask::new(test.feature_id, &test.project, TaskKind::Build, "Bring the owner's changes in")
    };
    tools.store.add_tasks_from(
        test.id,
        vec![merge],
        &[],
        |test, ids| {
            test.start_testing_anew();
            test.depends_on.extend(ids);
        },
        |_| {},
    )?;

    Ok(())
}
