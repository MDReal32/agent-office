use super::hire_change::HireChange;
use crate::workspace::constants::OFFICE_CONFIG_FILE;

pub fn build_hire_prompt(change: &HireChange, base_branch: &str) -> String {
    let mut parts = vec![
        format!("The pull request goes into {base_branch}."),
        format!(
            "It adds the agent file {}:\n<agent-file>\n{}</agent-file>",
            change.agent_path.display(),
            change.agent_file
        ),
    ];
    if let Some(room) = &change.room {
        parts.push(format!(
            "It also sets the {} room's departments in {OFFICE_CONFIG_FILE} to: {}.",
            room.id,
            room.departments.join(", ")
        ));
    }

    parts.join("\n\n")
}
