use std::path::Path;

use super::person::Person;
use super::read_person::read_person;
use crate::workspace::office_config::OfficeConfig;
use crate::workspace::read_home_offices::read_home_offices;

/// Who the coordinator of a home's only repository is, as that repository describes them. They sit at
/// the office's own desk for the coordinator, since such a home has no master. None for any other
/// office, and for a repository that describes nobody.
pub fn read_only_coordinator_person(home: &Path, config: &OfficeConfig) -> Option<Person> {
    if config.repos.is_empty() || config.needs_master() {
        return None;
    }
    let offices = read_home_offices(home, config);
    let office = offices.only_office()?;
    let coordinator = &office.config.coordinator;
    let file = coordinator.person.as_ref().map_or_else(
        || office.agents_directory().join(format!("{}.md", coordinator.agent)),
        |person| office.root.join(person),
    );

    read_person(&file).unwrap_or_else(|error| {
        tracing::warn!(%error, repository = office.name, "the coordinator's person can't be read");
        None
    })
}
