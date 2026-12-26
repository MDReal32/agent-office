use super::constants::{LISTED_IDEAS, LISTED_TEXT_LENGTH};
use super::idea::Idea;
use crate::work::text::shorten::shorten;

/// The newest ideas, one line each, for the coordinator.
pub fn describe_ideas(ideas: &[Idea]) -> String {
    if ideas.is_empty() {
        return "There are no ideas yet.".to_owned();
    }
    let lines: Vec<String> = ideas.iter().rev().take(LISTED_IDEAS).map(describe).collect();

    lines.join("\n")
}

fn describe(idea: &Idea) -> String {
    let feature = idea
        .feature_id
        .map(|id| format!(", built as #{id}"))
        .unwrap_or_default();
    let reason = idea
        .reason
        .as_ref()
        .map(|reason| format!(" The owner said: {}", shorten(reason, LISTED_TEXT_LENGTH)))
        .unwrap_or_default();

    format!(
        "- idea {} for {}, {}{feature}: “{}”. {}{reason}",
        idea.id,
        idea.project,
        idea.state.name(),
        idea.title,
        shorten(&idea.words[idea.newest_version()].text, LISTED_TEXT_LENGTH)
    )
}
