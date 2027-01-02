use std::collections::{HashSet, VecDeque};

use super::constants::VISITOR_DESKS_MAX;
use super::floor_plan::FloorPlan;

/// The plan as it stands, the ids of those the workspace itself seated, as opposed to those the office
/// seated since, and the visitors among the latter, the one that has shown no work the longest first.
#[derive(Debug, Clone)]
pub struct FloorPlanState {
    pub plan: FloorPlan,
    pub furnished_ids: HashSet<String>,
    pub visitors: VecDeque<String>,
}

impl FloorPlanState {
    /// Notes that a visitor is at work, so the others make room before it does.
    pub fn note_visitor(&mut self, id: &str) {
        if let Some(position) = self.visitors.iter().position(|visitor| visitor == id) {
            self.visitors.remove(position);
            self.visitors.push_back(id.to_owned());
        }
    }

    /// Seats a new visitor among the others, and answers whose desk it was given when none was free.
    pub fn add_visitor(&mut self, id: &str) -> Option<String> {
        let made_room = (self.visitors.len() >= VISITOR_DESKS_MAX)
            .then(|| self.visitors.pop_front())
            .flatten();
        if let Some(left) = &made_room {
            self.plan.occupants.retain(|occupant| &occupant.id != left);
        }
        self.visitors.push_back(id.to_owned());

        made_room
    }
}
