use indexmap::IndexMap;

use super::read_words::read_words;
use crate::workspace::project_config::ProjectConfig;

/// The project named within a short phrase such as “pause shop”, and the phrase without its name.
pub fn take_project_out(words: &[String], projects: &IndexMap<String, ProjectConfig>) -> Option<(String, Vec<String>)> {
    projects.iter().find_map(|(project, config)| {
        std::iter::once(project).chain(&config.also_called).find_map(|name| {
            let name = read_words(name);
            let start = words
                .windows(name.len().max(1))
                .position(|part| part == name.as_slice())?;
            let rest = [&words[..start], &words[start + name.len()..]].concat();

            Some((project.clone(), rest))
        })
    })
}
