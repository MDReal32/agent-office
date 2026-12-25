use crate::work::flow::work_tools::WorkTools;

/// The project a message is about: the one it names, else the most likely one, with whether that was
/// a guess. Likely is one whose name is in the text, then the one the owner last asked something for.
pub fn choose_project(tools: &WorkTools, named: Option<&str>, text: &str) -> rusqlite::Result<Option<(String, bool)>> {
    if let Some(named) = named.filter(|named| tools.config.projects.contains_key(*named)) {
        return Ok(Some((named.to_owned(), false)));
    }
    let mut names = tools.config.projects.iter();
    if let (Some((only, _)), None) = (names.next(), names.next()) {
        return Ok(Some((only.clone(), false)));
    }
    let text = text.to_lowercase();
    let mentioned = tools.config.projects.iter().find(|(name, config)| {
        std::iter::once(*name)
            .chain(&config.also_called)
            .any(|name| text.contains(&name.to_lowercase()))
    });
    if let Some((name, _)) = mentioned {
        return Ok(Some((name.clone(), true)));
    }
    let last = tools
        .store
        .features()?
        .into_iter()
        .rev()
        .map(|feature| feature.project)
        .find(|project| tools.config.projects.contains_key(project));

    Ok(last
        .or_else(|| tools.config.projects.keys().next().cloned())
        .map(|project| (project, true)))
}
