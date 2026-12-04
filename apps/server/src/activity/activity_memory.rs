use std::collections::HashMap;

use super::said_text::SaidText;
use crate::events::plan_item::PlanItem;

/// What the office remembers between hook calls. `handbacks` holds each running subagent's report,
/// by agent id, from its `SubagentHandback` call until it stops. `said` holds what each session last
/// said in its current turn, by its desk id, so it is said only once. `plans` holds each session's
/// task list, by session id, so a change to it can be applied.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActivityMemory {
    pub handbacks: HashMap<String, String>,
    pub said: HashMap<String, SaidText>,
    pub plans: HashMap<String, Vec<PlanItem>>,
}
