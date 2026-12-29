use crate::brief::constants::COMPANY_BRIEF_FILE;
use crate::floor_plan::read_repository_coordinator_person::read_repository_coordinator_person;
use crate::workspace::home_offices::HomeOffices;

/// What the owner is told once a repository is connected.
pub fn describe_connected(home: &HomeOffices, name: &str) -> String {
    let office = home.offices.iter().find(|office| office.name == name);
    let coordinator = office
        .and_then(|office| read_repository_coordinator_person(office))
        .map_or_else(
            || "It has a coordinator of its own now".to_owned(),
            |person| format!("{} coordinates it", person.name),
        );
    let has_brief = office.is_some_and(|office| office.root.join(COMPANY_BRIEF_FILE).is_file());
    let brief = if has_brief {
        ""
    } else {
        " It has no company brief yet, so have it written on the page when you have a minute."
    };

    let untestable: Vec<&str> = home
        .by_project
        .iter()
        .filter(|(project, office)| {
            office.name == name
                && home
                    .projects
                    .get(*project)
                    .is_some_and(|config| config.app.is_none() && config.alpha.is_none())
        })
        .map(|(project, _)| project.as_str())
        .collect();
    let test = if untestable.is_empty() {
        String::new()
    } else {
        format!(
            " Nobody can test {} yet: its `office.yml` doesn't say how to start the app.",
            untestable.join(", ")
        )
    };

    format!("{name} is in 🎉 {coordinator}, and you keep talking to me.{brief}{test} What should we do there first?")
}
