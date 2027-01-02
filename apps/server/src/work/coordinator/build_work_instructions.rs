use indexmap::IndexMap;

use super::constants::WORK_INSTRUCTIONS;
use crate::workspace::project_config::ProjectConfig;

/// What the coordinator is told of the office's own work and its projects.
pub fn build_work_instructions(projects: &IndexMap<String, ProjectConfig>) -> String {
    let names: Vec<String> = projects
        .iter()
        .map(|(name, config)| {
            if config.also_called.is_empty() {
                return format!("- {name}");
            }

            format!("- {name}, also called {}", config.also_called.join(", "))
        })
        .collect();

    format!("{WORK_INSTRUCTIONS}\n\nProjects:\n{}", names.join("\n"))
}
