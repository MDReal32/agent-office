use crate::work::tasks::task_phase::TaskPhase;

/// What the folder of a task's step is called.
pub fn name_step_folder(task_id: i64, phase: TaskPhase) -> String {
    let purpose = match phase {
        TaskPhase::Learn | TaskPhase::Plan => "plan",
        TaskPhase::Build | TaskPhase::Fix => "build",
        TaskPhase::Review => "review",
        TaskPhase::TestLocally | TaskPhase::TestAlpha | TaskPhase::TestMobile => "test",
    };

    format!("{task_id}-{purpose}")
}
