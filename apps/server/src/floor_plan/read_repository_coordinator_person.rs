use super::person::Person;
use super::read_person::read_person;
use crate::workspace::repository_office::RepositoryOffice;

/// Who a repository's coordinator is drawn as, None when the repository describes nobody.
pub fn read_repository_coordinator_person(office: &RepositoryOffice) -> Option<Person> {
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
