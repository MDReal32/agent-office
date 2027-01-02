use crate::work::tasks::task_phase::TaskPhase;
use crate::workspace::project_config::ProjectConfig;

/// The first way the project can be tested, or None when `office.yml` names none.
pub fn find_first_test_phase(config: &ProjectConfig) -> Option<TaskPhase> {
    if config.app.is_some() {
        return Some(TaskPhase::TestLocally);
    }

    find_next_test_phase(config, TaskPhase::TestLocally)
}

/// Where a feature is tested after it passed `phase`: on this machine, then on alpha, then in the
/// mobile app.
pub fn find_next_test_phase(config: &ProjectConfig, phase: TaskPhase) -> Option<TaskPhase> {
    let is_local = phase == TaskPhase::TestLocally;
    if is_local && config.alpha.is_some() {
        return Some(TaskPhase::TestAlpha);
    }
    let has_mobile_left = phase != TaskPhase::TestMobile && config.mobile.is_some();

    has_mobile_left.then_some(TaskPhase::TestMobile)
}
