use std::path::Path;

use super::floor_plan_error::FloorPlanError;
use super::list_agent_files::list_agent_files;
use super::read_workspace_agent::read_workspace_agent;
use super::workspace_agent::WorkspaceAgent;

/// The agents defined in the workspace's agents folder, in the order of their file names, or none
/// when the folder isn't there. Two files with one agent's name are refused, since they'd share a desk.
pub fn read_workspace_agents(agents_directory: &Path) -> Result<Vec<WorkspaceAgent>, FloorPlanError> {
    let agent_files = list_agent_files(agents_directory).map_err(|source| FloorPlanError::Read {
        path: agents_directory.to_path_buf(),
        source,
    })?;

    let mut agents: Vec<WorkspaceAgent> = Vec::with_capacity(agent_files.len());
    for path in &agent_files {
        let agent = read_workspace_agent(path)?;
        if agents.iter().any(|other| other.id == agent.id) {
            return Err(FloorPlanError::AgentFileInvalid {
                path: path.clone(),
                reason: format!("another agent file is called {} too", agent.id),
            });
        }
        agents.push(agent);
    }

    Ok(agents)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::read_workspace_agents;
    use crate::floor_plan::floor_plan_error::FloorPlanError;
    use crate::floor_plan::workspace_agent::WorkspaceAgent;

    const LOOK_JSON: &str = r##"{"skin": "#c98e64", "hair": "short", "hairColor": "#1c1410", "top": "#0f766e", "bottom": "#1e293b", "glasses": false, "beard": true}"##;

    fn write_agent_file(directory: &Path, file_name: &str, frontmatter: &str) {
        std::fs::write(
            directory.join(file_name),
            format!("---\n{frontmatter}---\n\nYou are an agent.\n"),
        )
        .unwrap();
    }

    #[test]
    fn reads_each_agent_name_department_and_person_in_the_order_of_their_files() {
        let directory = tempfile::tempdir().unwrap();
        write_agent_file(directory.path(), "qa-e2e.md", "name: qa-e2e\ndepartment: qa\n");
        write_agent_file(
            directory.path(),
            "po-proxy.md",
            &format!("name: po-proxy\ndepartment: po\nperson:\n  name: Rashad\n  gender: male\n  look: {LOOK_JSON}\n"),
        );

        let agents = read_workspace_agents(directory.path()).unwrap();

        assert_eq!(agents[0].id, "po-proxy");
        assert_eq!(agents[0].department.as_deref(), Some("po"));
        assert_eq!(agents[0].person.as_ref().unwrap().name, "Rashad");
        assert_eq!(
            agents[1],
            WorkspaceAgent {
                id: "qa-e2e".to_owned(),
                department: Some("qa".to_owned()),
                person: None
            }
        );
    }

    #[test]
    fn names_an_agent_after_its_file_when_the_file_gives_no_name() {
        let directory = tempfile::tempdir().unwrap();
        write_agent_file(directory.path(), "helper.md", "description: Helps.\n");

        assert_eq!(
            read_workspace_agents(directory.path()).unwrap(),
            vec![WorkspaceAgent {
                id: "helper".to_owned(),
                department: None,
                person: None
            }]
        );
    }

    #[test]
    fn skips_anything_but_markdown_files_and_finds_none_without_the_folder() {
        let directory = tempfile::tempdir().unwrap();
        write_agent_file(directory.path(), "notes.txt", "name: notes\n");
        std::fs::create_dir(directory.path().join("drafts.md")).unwrap();

        assert_eq!(read_workspace_agents(directory.path()).unwrap(), vec![]);
        assert_eq!(
            read_workspace_agents(&directory.path().join("missing")).unwrap(),
            vec![]
        );
    }

    #[test]
    fn refuses_a_file_whose_department_is_empty() {
        let directory = tempfile::tempdir().unwrap();
        write_agent_file(directory.path(), "qa-e2e.md", "name: qa-e2e\ndepartment: ''\n");

        assert!(matches!(
            read_workspace_agents(directory.path()),
            Err(FloorPlanError::AgentFileInvalid { .. })
        ));
    }

    #[test]
    fn refuses_a_second_file_with_the_same_agent_name() {
        let directory = tempfile::tempdir().unwrap();
        write_agent_file(directory.path(), "qa-e2e.md", "name: qa-e2e\n");
        write_agent_file(directory.path(), "qa-e2e copy.md", "name: qa-e2e\n");

        assert_eq!(
            read_workspace_agents(directory.path()).unwrap_err().to_string(),
            format!(
                "the agent file {} is not valid: another agent file is called qa-e2e too",
                directory.path().join("qa-e2e.md").display()
            )
        );
    }
}
