use super::roster_agent::RosterAgent;

pub fn describe_office_agent(agent: &RosterAgent) -> String {
    let name = agent.person.as_ref().map_or("not drawn", |person| person.name.as_str());
    let department = agent.department.as_deref().unwrap_or("no department");

    format!("- {} ({name}, {department}): {}", agent.id, agent.description)
}
