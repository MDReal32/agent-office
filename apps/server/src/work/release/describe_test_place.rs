use crate::work::tasks::task_phase::TaskPhase;

pub fn describe_test_place(phase: TaskPhase) -> &'static str {
    match phase {
        TaskPhase::TestAlpha => "on alpha",
        TaskPhase::TestMobile => "in the mobile app",
        _ => "on the office's machine",
    }
}
