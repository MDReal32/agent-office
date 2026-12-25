use indexmap::IndexMap;

use crate::workspace::project_config::ProjectConfig;

const SEPARATORS: [&str; 3] = [":", " - ", " — "];

/// Splits a message such as “Shop: add a wish list” into the project it names and the rest.
pub fn split_project<'a>(text: &'a str, projects: &IndexMap<String, ProjectConfig>) -> Option<(String, &'a str)> {
    SEPARATORS.iter().find_map(|separator| {
        let (named, rest) = text.split_once(separator)?;
        let named = named.trim().to_lowercase();
        let (name, _) = projects.iter().find(|(name, config)| {
            name.to_lowercase() == named || config.also_called.iter().any(|other| other.to_lowercase() == named)
        })?;

        Some((name.clone(), rest.trim()))
    })
}
