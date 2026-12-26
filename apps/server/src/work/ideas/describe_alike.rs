use super::are_alike::are_alike;
use super::idea_input::IdeaInput;
use crate::work::flow::work_tools::WorkTools;
use crate::work::tasks::feature_state::FeatureState;

/// The ideas and features of the project this one looks like, one line each.
pub fn describe_alike(tools: &WorkTools, project: &str, input: &IdeaInput) -> rusqlite::Result<Vec<String>> {
    let mut lines = Vec::new();
    for idea in tools.ideas.store.ideas()? {
        let text = &idea.words[idea.newest_version()].text;
        if idea.project != project || !are_alike((&input.title, &input.text), (&idea.title, text)) {
            continue;
        }
        let reason = idea.reason.map(|reason| format!(": {reason}")).unwrap_or_default();
        lines.push(format!(
            "- idea {} “{}”, {}{reason}",
            idea.id,
            idea.title,
            idea.state.name()
        ));
    }
    for feature in tools.store.features()? {
        let is_wanted = feature.project == project && feature.state != FeatureState::Cancelled;
        if is_wanted && are_alike((&input.title, ""), (&feature.title, "")) {
            lines.push(format!(
                "- feature #{} “{}”, which the office was asked to build",
                feature.id, feature.title
            ));
        }
    }

    Ok(lines)
}
