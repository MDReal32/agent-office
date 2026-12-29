use std::path::Path;

use super::person::Person;
use super::read_repository_coordinator_person::read_repository_coordinator_person;
use crate::workspace::office_config::OfficeConfig;
use crate::workspace::read_home_offices::read_home_offices;

/// Who the coordinator of a home's only repository is, as that repository describes them. They sit at
/// the office's own desk for the coordinator, since such a home has no master. None for any other
/// office, and for a repository that describes nobody.
pub fn read_only_coordinator_person(home: &Path, config: &OfficeConfig) -> Option<Person> {
    let offices = read_home_offices(home, config);
    let office = offices.only_office()?;

    read_repository_coordinator_person(office)
}
