use super::plan_change::PlanChange;
use crate::events::plan_item::PlanItem;
use crate::events::plan_item_status::PlanItemStatus;

/// The task list after the desktop app's plan tool changes it: `items` replace the list, `advance`
/// completes the step in progress and starts the next pending one, and `done` and `start` complete or
/// start steps by position.
pub fn apply_plan_change(current: &[PlanItem], change: PlanChange) -> Vec<PlanItem> {
    let mut next = change.items.unwrap_or(current).to_vec();
    if change.advance {
        let active = next.iter().position(|item| item.status == PlanItemStatus::InProgress);
        let following = next.iter().enumerate().position(|(index, item)| {
            active.is_none_or(|active| index > active) && item.status == PlanItemStatus::Pending
        });
        if let Some(active) = active {
            next[active].status = PlanItemStatus::Completed;
        }
        if let Some(following) = following {
            next[following].status = PlanItemStatus::InProgress;
        }
    }
    for (index, item) in next.iter_mut().enumerate() {
        let position = u32::try_from(index + 1).unwrap_or(u32::MAX);
        if change.done.contains(&position) {
            item.status = PlanItemStatus::Completed;
        }
        if change.start == Some(position) {
            item.status = PlanItemStatus::InProgress;
        }
    }

    next
}

#[cfg(test)]
mod tests {
    use super::apply_plan_change;
    use crate::activity::plan_change::PlanChange;
    use crate::events::plan_item::PlanItem;
    use crate::events::plan_item_status::PlanItemStatus::{self, Completed, InProgress, Pending};

    fn step(content: &str, status: PlanItemStatus) -> PlanItem {
        PlanItem {
            content: content.to_owned(),
            status,
        }
    }

    fn plan() -> Vec<PlanItem> {
        vec![
            step("Read the code", Completed),
            step("Make the change", InProgress),
            step("Run the checks", Pending),
        ]
    }

    fn statuses(items: &[PlanItem]) -> Vec<PlanItemStatus> {
        items.iter().map(|item| item.status).collect()
    }

    #[test]
    fn replaces_the_list_with_new_steps() {
        let start_over = [step("Start over", Pending)];

        let next = apply_plan_change(
            &plan(),
            PlanChange {
                items: Some(&start_over),
                ..PlanChange::default()
            },
        );

        assert_eq!(next, start_over);
    }

    #[test]
    fn advances_from_the_step_in_progress_to_the_next_pending_one() {
        let next = apply_plan_change(
            &plan(),
            PlanChange {
                advance: true,
                ..PlanChange::default()
            },
        );

        assert_eq!(statuses(&next), [Completed, Completed, InProgress]);
    }

    #[test]
    fn completes_and_starts_steps_by_position_counting_from_one() {
        let next = apply_plan_change(
            &plan(),
            PlanChange {
                done: &[2],
                start: Some(3),
                ..PlanChange::default()
            },
        );

        assert_eq!(statuses(&next), [Completed, Completed, InProgress]);
    }
}
