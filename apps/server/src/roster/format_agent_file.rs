use serde_norway::{Mapping, Value};

use super::constants::TOOLS_SEPARATOR;
use super::insert_setting_after::insert_setting_after;
use super::roster_agent::RosterAgent;

/// An agent file's text: the frontmatter it had, its edited settings set in place or, when empty,
/// removed, and its instructions as the text below. A setting it hadn't yet comes after the one before it
/// here, so a reader finds an agent's model and its backup together.
pub fn format_agent_file(agent: &RosterAgent, frontmatter: &Mapping) -> Result<String, serde_norway::Error> {
    let mut edited = frontmatter.clone();
    let tools = (!agent.tools.is_empty()).then(|| agent.tools.join(TOOLS_SEPARATOR));
    let settings = [
        ("name", Some(Value::from(agent.id.clone()))),
        ("description", Some(Value::from(agent.description.clone()))),
        ("department", agent.department.clone().map(Value::from)),
        ("model", agent.model.clone().map(Value::from)),
        ("backup-model", agent.backup_model.clone().map(Value::from)),
        ("effort", agent.effort.map(|effort| Value::from(effort.as_str()))),
        ("tools", tools.map(Value::from)),
        ("person", agent.person.as_ref().map(serde_norway::to_value).transpose()?),
    ];
    let mut previous = None;
    for (key, value) in settings {
        let Some(value) = value else {
            edited.shift_remove(key);
            continue;
        };
        edited = insert_setting_after(edited, previous, key, value);
        previous = Some(key);
    }

    Ok(format!(
        "---\n{}---\n\n{}\n",
        serde_norway::to_string(&edited)?,
        agent.instructions.trim()
    ))
}
