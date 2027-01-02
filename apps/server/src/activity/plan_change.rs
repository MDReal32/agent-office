use crate::events::plan_item::PlanItem;

/// A change the desktop app's plan tool makes to a task list: new steps, or steps moved on by
/// position, counting from 1.
#[derive(Debug, Clone, Copy, Default)]
pub struct PlanChange<'a> {
    pub items: Option<&'a [PlanItem]>,
    pub advance: bool,
    pub done: &'a [u32],
    pub start: Option<u32>,
}
