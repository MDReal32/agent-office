use super::constants::CHOSEN_PAUSE_LIMIT;
use crate::workspace::usage_thresholds::UsageThresholds;

/// The `usual` thresholds moved to a chosen stop: the smaller team before it and the pause after it keep
/// their distance from it. The pause stays under 100, so that saving the work still fits into the plan,
/// unless the owner chose to use the plan up.
pub fn apply_chosen_stop(usual: UsageThresholds, stop_at: u8) -> UsageThresholds {
    let before = usual.no_new_tasks_from - usual.few_agents_from;
    let after = usual.pause_from - usual.no_new_tasks_from;

    UsageThresholds {
        few_agents_from: stop_at.saturating_sub(before),
        no_new_tasks_from: stop_at,
        pause_from: stop_at.saturating_add(after).min(CHOSEN_PAUSE_LIMIT).max(stop_at),
    }
}

#[cfg(test)]
mod tests {
    use super::apply_chosen_stop;
    use crate::workspace::usage_thresholds::UsageThresholds;

    #[test]
    fn keeps_the_distances_and_leaves_room_to_save() {
        let thresholds = |stop_at| {
            let applied = apply_chosen_stop(UsageThresholds::default(), stop_at);
            (applied.few_agents_from, applied.no_new_tasks_from, applied.pause_from)
        };

        assert_eq!(thresholds(80), (70, 80, 85));
        assert_eq!(thresholds(90), (80, 90, 95));
        assert_eq!(thresholds(95), (85, 95, 98));
        assert_eq!(thresholds(75), (65, 75, 80));
        assert_eq!(thresholds(100), (90, 100, 100));
    }
}
