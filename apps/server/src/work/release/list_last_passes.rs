use crate::work::tasks::feature::Feature;
use crate::work::tasks::task_phase::TaskPhase;
use crate::work::tasks::test_record::TestRecord;

/// The last test of each kind that a feature passed, which is what its release rests on.
pub fn list_last_passes(feature: &Feature) -> Vec<&TestRecord> {
    [TaskPhase::TestLocally, TaskPhase::TestAlpha, TaskPhase::TestMobile]
        .iter()
        .filter_map(|phase| {
            feature
                .tests
                .iter()
                .rev()
                .find(|test| test.phase == *phase && test.passed)
        })
        .collect()
}
