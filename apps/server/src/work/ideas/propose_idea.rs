use super::describe_alike::describe_alike;
use super::idea_input::IdeaInput;
use crate::work::flow::work_tools::WorkTools;
use crate::work::talk::speaker::Speaker;

/// Puts an idea before the owner, unless there is one like it.
pub fn propose_idea(tools: &WorkTools, project: &str, speaker: Speaker, input: &IdeaInput) -> Result<String, String> {
    if !input.is_different {
        let alike = describe_alike(tools, project, input).map_err(|error| error.to_string())?;
        if !alike.is_empty() {
            return Err(format!(
                "Not posted, since it looks like this:\n{}\nIf yours is another one, say in its text what differs and send it again with `is_different`. If it isn't, leave it.",
                alike.join("\n")
            ));
        }
    }
    let idea = tools
        .ideas
        .add(project, speaker, &input.title, &input.text)
        .map_err(|error| error.to_string())?;

    Ok(format!(
        "It's idea {} for {project} now, and the owner finds it in the ideas channel. Don't build it before they say yes.",
        idea.id
    ))
}
