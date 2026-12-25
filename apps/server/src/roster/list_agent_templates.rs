use super::agent_template_files::AgentTemplateFiles;
use super::constants::EVERY_TEMPLATE_INSTRUCTIONS;
use super::parse_agent_markdown::parse_agent_markdown;
use super::roster_agent::RosterAgent;

/// The agents a founder can start a new one from, in the order of their departments. Each has the
/// instructions of its role, then those every role shares.
pub fn list_agent_templates() -> Result<Vec<RosterAgent>, String> {
    let mut templates = AgentTemplateFiles::iter()
        .map(|file_name| {
            let file = AgentTemplateFiles::get(&file_name)
                .map(|file| file.data)
                .unwrap_or_default();
            let (mut agent, _) = parse_agent_markdown(&String::from_utf8_lossy(&file), &file_name)
                .map_err(|reason| format!("the agent template {file_name} is not valid: {reason}"))?;
            agent.instructions = format!("{}\n\n{EVERY_TEMPLATE_INSTRUCTIONS}", agent.instructions.trim_end());

            Ok(agent)
        })
        .collect::<Result<Vec<_>, String>>()?;
    templates.sort_by(|one, other| (&one.department, &one.id).cmp(&(&other.department, &other.id)));

    Ok(templates)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::list_agent_templates;
    use crate::roster::agent_template_files::AgentTemplateFiles;
    use crate::roster::is_roster_id::is_roster_id;

    #[test]
    fn every_template_is_a_whole_agent_that_can_be_hired_as_it_is() {
        let templates = list_agent_templates().unwrap();

        assert_eq!(templates.len(), AgentTemplateFiles::iter().count());
        for template in &templates {
            let id = &template.id;
            assert!(AgentTemplateFiles::get(&format!("{id}.md")).is_some(), "{id}");
            assert!(is_roster_id(id), "{id}");
            assert!(!template.description.is_empty(), "{id}");
            assert!(template.department.as_deref().is_some_and(is_roster_id), "{id}");
            assert!(!template.tools.is_empty(), "{id}");
            assert!(
                template.model.is_some() && template.model != template.backup_model,
                "{id}"
            );
            assert!(template.instructions.starts_with("You are "), "{id}");
            assert!(template.instructions.contains("## What you hand back"), "{id}");
        }
    }

    #[test]
    fn no_two_templates_share_a_persons_name() {
        let templates = list_agent_templates().unwrap();

        let names: HashSet<_> = templates
            .iter()
            .filter_map(|template| template.person.as_ref())
            .map(|person| person.name.as_str())
            .collect();

        assert_eq!(names.len(), templates.len());
    }
}
