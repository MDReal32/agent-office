use super::find_mentioned_project::find_mentioned_project;
use crate::work::flow::work_tools::WorkTools;

/// The project a message is about: the one it names, else the most likely one, with whether that was
/// a guess. Likely is one whose name is in the text, then the one the owner last asked something for.
pub fn choose_project(tools: &WorkTools, named: Option<&str>, text: &str) -> rusqlite::Result<Option<(String, bool)>> {
    let known = tools.projects();
    let projects = &known.configs;
    if let Some(named) = named.filter(|named| projects.contains_key(*named)) {
        return Ok(Some((named.to_owned(), false)));
    }
    let mut names = projects.iter();
    if let (Some((only, _)), None) = (names.next(), names.next()) {
        return Ok(Some((only.clone(), false)));
    }
    if let Some(name) = find_mentioned_project(text, projects) {
        return Ok(Some((name.to_owned(), true)));
    }
    let last = tools
        .store
        .features()?
        .into_iter()
        .rev()
        .map(|feature| feature.project)
        .find(|project| projects.contains_key(project));

    Ok(last
        .or_else(|| projects.keys().next().cloned())
        .map(|project| (project, true)))
}
