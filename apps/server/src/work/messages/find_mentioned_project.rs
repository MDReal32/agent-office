use indexmap::IndexMap;

use crate::workspace::project_config::ProjectConfig;

/// The first project whose name, or another name of it, is somewhere in the text.
pub fn find_mentioned_project<'a>(text: &str, projects: &'a IndexMap<String, ProjectConfig>) -> Option<&'a str> {
    let text = text.to_lowercase();

    projects
        .iter()
        .find(|(name, config)| {
            std::iter::once(*name)
                .chain(&config.also_called)
                .any(|name| text.contains(&name.to_lowercase()))
        })
        .map(|(name, _)| name.as_str())
}
