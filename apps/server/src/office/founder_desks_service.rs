use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::constants::FOUNDER_AWAY_GRACE;
use super::founder_attendance::FounderAttendance;
use super::founder_desks_state::FounderDesksState;
use crate::events::office_event::OfficeEvent;
use crate::events::office_event_bus::OfficeEventBus;
use crate::floor_plan::floor_plan_service::FloorPlanService;

/// Sits a founder at their desk while they have the office page open, counting every open event
/// stream, so a second tab or a reload never empties the desk. The desk itself stays: only the
/// founder comes and goes.
#[derive(Debug)]
pub struct FounderDesksService {
    floor_plan: Arc<FloorPlanService>,
    events: Arc<OfficeEventBus>,
    state: Mutex<FounderDesksState>,
}

impl FounderDesksService {
    pub fn new(floor_plan: Arc<FloorPlanService>, events: Arc<OfficeEventBus>) -> Self {
        Self {
            floor_plan,
            events,
            state: Mutex::new(FounderDesksState::default()),
        }
    }

    /// Seats the founder now, and keeps them seated until the attendance is dropped.
    pub fn attend(self: &Arc<Self>, founder_desk_id: &str) -> FounderAttendance {
        self.arrive(founder_desk_id);

        FounderAttendance {
            founder_desks: self.clone(),
            founder_desk_id: founder_desk_id.to_owned(),
        }
    }

    fn arrive(&self, founder_desk_id: &str) {
        let mut state = self.lock();
        *state.open_streams.entry(founder_desk_id.to_owned()).or_default() += 1;
        if let Some(leaving) = state.leaving.remove(founder_desk_id) {
            leaving.abort();
            return;
        }
        if self.floor_plan.current().present.iter().any(|id| id == founder_desk_id) {
            return;
        }
        let seating = self.floor_plan.seat_founder(founder_desk_id);
        if seating.arrived {
            self.events.publish(OfficeEvent::OccupantArrived {
                occupant: seating.occupant,
            });
        }
        self.set_present(founder_desk_id, true);
    }

    /// A page that reloads or reconnects closes its stream and opens another a moment later, so the
    /// founder leaves only once no stream of theirs has been open for `FOUNDER_AWAY_GRACE`.
    pub fn depart(self: &Arc<Self>, founder_desk_id: &str) {
        let mut state = self.lock();
        let remaining = state
            .open_streams
            .get(founder_desk_id)
            .copied()
            .unwrap_or(1)
            .saturating_sub(1);
        if remaining > 0 {
            state.open_streams.insert(founder_desk_id.to_owned(), remaining);
            return;
        }
        state.open_streams.remove(founder_desk_id);
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            self.set_present(founder_desk_id, false);
            return;
        };
        let founder_desks = self.clone();
        let desk_id = founder_desk_id.to_owned();
        let timer = runtime.spawn(async move {
            tokio::time::sleep(FOUNDER_AWAY_GRACE).await;
            founder_desks.leave(&desk_id);
        });
        state.leaving.insert(founder_desk_id.to_owned(), timer);
    }

    fn leave(&self, founder_desk_id: &str) {
        let mut state = self.lock();
        if state.leaving.remove(founder_desk_id).is_none() {
            return;
        }
        drop(state);
        self.set_present(founder_desk_id, false);
    }

    fn set_present(&self, founder_desk_id: &str, present: bool) {
        self.floor_plan.set_present(founder_desk_id, present);
        self.events.publish(OfficeEvent::PresenceChanged {
            actor_id: founder_desk_id.to_owned(),
            present,
        });
    }

    fn lock(&self) -> MutexGuard<'_, FounderDesksState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
