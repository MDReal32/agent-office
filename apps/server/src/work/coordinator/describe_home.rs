use super::constants::HOME_INSTRUCTIONS;
use crate::workspace::home_offices::HomeOffices;

/// What the master coordinator is told of the repositories' coordinators, and of the repositories
/// nothing can be done in.
pub fn describe_home(home: &HomeOffices) -> String {
    let repositories: Vec<String> = home
        .offices
        .iter()
        .map(|office| {
            let projects: Vec<&str> = home
                .by_project
                .iter()
                .filter(|(_, owner)| owner.name == office.name)
                .map(|(project, _)| project.as_str())
                .collect();

            format!("- {}, with the project {}", office.name, projects.join(" and "))
        })
        .collect();
    let mut text = format!("{HOME_INSTRUCTIONS}\n\nRepositories:\n{}", repositories.join("\n"));
    if !home.broken.is_empty() {
        let broken: Vec<String> = home
            .broken
            .iter()
            .map(|(name, problem)| format!("- {name}: {problem}"))
            .collect();
        text.push_str(&format!(
            "\n\nNothing can be done in these until the owner puts them right and restarts the office. Say so when they come up:\n{}",
            broken.join("\n")
        ));
    }

    text
}
