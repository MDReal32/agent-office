use crate::work::flow::work_tools::WorkTools;
use crate::work::talk::list_open_questions::list_open_questions;

/// What the agents ask each other and haven't settled, for the coordinator, who may answer in the
/// owner's name.
pub fn describe_questions(tools: &WorkTools) -> rusqlite::Result<String> {
    let mut lines = Vec::new();
    for question in list_open_questions(tools)? {
        let title = tools
            .store
            .feature(question.feature_id)?
            .map(|feature| feature.title)
            .unwrap_or_default();
        let waits = if question.is_owner_asked {
            ", which waits for the owner"
        } else {
            ""
        };
        lines.push(format!(
            "- question {} of the {} in “{title}”{waits}: {}",
            question.id,
            question.asker.name(),
            question.text
        ));
    }
    if lines.is_empty() {
        return Ok(String::new());
    }

    Ok(format!("\n\nOpen questions:\n{}", lines.join("\n")))
}
