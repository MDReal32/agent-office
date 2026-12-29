use std::path::Path;

use super::coordination::Coordination;
use super::floor_plan::FloorPlan;
use super::occupant::Occupant;
use super::occupant_kind::OccupantKind;
use super::read_repository_coordinator_person::read_repository_coordinator_person;
use crate::workspace::office_config::OfficeConfig;
use crate::workspace::read_home_offices::read_home_offices;

/// Marks who coordinates what. Beside a master the coordinator of each repository that works gets a desk
/// too, in the master's room and right after the master's own.
pub fn seat_coordinators(plan: &mut FloorPlan, home: &Path, config: &OfficeConfig) {
    let has_master = config.needs_master();
    let Some(index) = plan.occupants.iter().position(|seated| seated.id == plan.coordinator) else {
        return;
    };
    plan.occupants[index].coordination = Some(Coordination {
        repository: config.repos.keys().next().filter(|_| !has_master).cloned(),
        is_master: has_master,
    });
    if !has_master {
        return;
    }

    let room_id = plan.occupants[index].room_id.clone();
    let beside_master: Vec<Occupant> = read_home_offices(home, config)
        .offices
        .iter()
        .filter(|office| plan.occupants.iter().all(|seated| seated.id != office.coordinator_desk))
        .map(|office| Occupant {
            id: office.coordinator_desk.clone(),
            kind: OccupantKind::Agent,
            room_id: room_id.clone(),
            department: None,
            person: read_repository_coordinator_person(office),
            hiring: None,
            coordination: Some(Coordination {
                repository: Some(office.name.clone()),
                is_master: false,
            }),
        })
        .collect();
    plan.occupants.splice(index + 1..=index, beside_master);
}
