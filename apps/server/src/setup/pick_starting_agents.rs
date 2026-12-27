use super::starting_agent::StartingAgent;
use crate::roster::is_roster_id::is_roster_id;
use crate::workspace::office_config::OfficeConfig;

/// The agents a workspace starts with: HR, and the coordinator unless `office.yml` already describes
/// one in files of its own. An office home gets the master coordinator, who passes work to the
/// coordinators of its repositories.
pub fn pick_starting_agents(config: &OfficeConfig) -> Vec<StartingAgent> {
    let hr = StartingAgent {
        template: "hr.md",
        id: "hr".to_owned(),
    };
    let coordinator = &config.coordinator;
    let is_described = coordinator.instructions.is_some() || coordinator.person.is_some();
    if is_described || !is_roster_id(&coordinator.agent) {
        return vec![hr];
    }

    let template = if config.office.is_some() {
        "master-coordinator.md"
    } else {
        "coordinator.md"
    };

    vec![
        StartingAgent {
            template,
            id: coordinator.agent.clone(),
        },
        hr,
    ]
}
