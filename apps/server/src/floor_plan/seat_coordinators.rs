use super::coordination::Coordination;
use super::floor_plan::FloorPlan;
use super::occupant::Occupant;
use super::occupant_kind::OccupantKind;
use super::read_repository_coordinator_person::read_repository_coordinator_person;
use crate::workspace::home_offices::HomeOffices;
use crate::workspace::office_config::OfficeConfig;

/// Marks who coordinates what. Beside a master the coordinator of each repository that works gets a desk
/// too, in the master's room and right after the master's own.
pub fn seat_coordinators(plan: &mut FloorPlan, home: &HomeOffices, config: &OfficeConfig) {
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
    let beside_master: Vec<Occupant> = home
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
            repository: None,
        })
        .collect();
    plan.occupants.splice(index + 1..=index, beside_master);
}
