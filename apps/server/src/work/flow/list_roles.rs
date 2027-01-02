use crate::roster::constants::HR_AGENT_ID;
use crate::roster::list_readable_agents::list_readable_agents;
use crate::roster::roster_agent::RosterAgent;
use crate::workspace::repository_office::RepositoryOffice;

const WRITING_TOOLS: [&str; 2] = ["Edit", "Write"];

/// The agents of a repository its coordinator can give a task to: those that may change files and have no other
/// part in the work, so nobody reviews or tests what they built themselves. A file that can't be read
/// costs only its own agent.
pub fn list_roles(office: &RepositoryOffice) -> Vec<RosterAgent> {
    let agents = &office.config.work.agents;
    let has_another_part = |id: &str| {
        id == office.config.coordinator.agent
            || id == HR_AGENT_ID
            || [&agents.planner, &agents.reviewer, &agents.tester]
                .into_iter()
                .flatten()
                .any(|name| name == id)
    };

    list_readable_agents(&office.agents_directory())
        .into_iter()
        .filter(|agent| !has_another_part(&agent.id) && may_write(&agent.tools))
        .collect()
}

fn may_write(tools: &[String]) -> bool {
    tools.is_empty() || tools.iter().any(|tool| WRITING_TOOLS.contains(&tool.as_str()))
}

#[cfg(test)]
mod tests {
    use super::list_roles;
    use crate::workspace::constants::OFFICE_CONFIG_FILE;
    use crate::workspace::read_repository_office::read_repository_office;
    use crate::workspace::work_config::WorkConfig;

    #[test]
    fn lists_who_may_build_and_nobody_with_another_part() {
        let repository = tempfile::tempdir().unwrap();
        let root = repository.path();
        std::fs::create_dir_all(root.join(".claude/agents")).unwrap();
        std::fs::create_dir_all(root.join(OFFICE_CONFIG_FILE).parent().unwrap()).unwrap();
        std::fs::write(
            root.join(OFFICE_CONFIG_FILE),
            "coordinator: {agent: lead}\nwork: {agents: {reviewer: critic}}",
        )
        .unwrap();
        for (id, tools) in [
            ("lead", ""),
            ("hr", ""),
            ("critic", ""),
            ("web", ""),
            ("server", "tools: Read, Edit, Bash"),
            ("lawyer", "tools: Read, Grep"),
        ] {
            let text = format!("---\nname: {id}\ndescription: d\n{tools}\n---\n\nWork.\n");
            std::fs::write(root.join(format!(".claude/agents/{id}.md")), text).unwrap();
        }
        std::fs::write(root.join(".claude/agents/broken.md"), "---\nname: [\n---\n").unwrap();
        let office =
            read_repository_office("shop", root, "shop-coordinator".to_owned(), &WorkConfig::default()).unwrap();

        let ids: Vec<String> = list_roles(&office).into_iter().map(|agent| agent.id).collect();

        assert_eq!(ids, ["server", "web"]);
    }
}
