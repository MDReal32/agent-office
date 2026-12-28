use std::collections::HashSet;
use std::path::Path;

use super::setup_error::SetupError;
use super::starting_agent::StartingAgent;
use super::starting_agents::StartingAgents;
use super::write_starting_agent::write_starting_agent;
use crate::company::company_facts::CompanyFacts;

/// Writes the agents a workspace starts with into its agents folder, each as its company would write
/// it, leaving a file of the same name that is already there as it is: from then on it is the
/// workspace's own. Answers each file with whether it was written.
pub fn write_starting_agents(
    agents_directory: &Path,
    company: &CompanyFacts,
    agents: &[StartingAgent],
) -> Result<Vec<(String, bool)>, SetupError> {
    let mut given = HashSet::new();

    agents
        .iter()
        .map(|agent| {
            let name = format!("{}.md", agent.id);
            let file = agents_directory.join(&name);
            if file.exists() {
                return Ok((name, false));
            }
            let failed = |error: std::io::Error| SetupError::Write {
                file: file.clone(),
                problem: error.to_string(),
            };
            let file_text = StartingAgents::get(agent.template)
                .map(|template| template.data)
                .unwrap_or_default();
            let text = write_starting_agent(&String::from_utf8_lossy(&file_text), &agent.id, company, &mut given)
                .map_err(SetupError::StartingAgents)?;
            std::fs::create_dir_all(agents_directory).map_err(failed)?;
            std::fs::write(&file, text).map_err(failed)?;

            Ok((name, true))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::write_starting_agents;
    use crate::company::read_company_facts::read_company_facts;
    use crate::floor_plan::gender::Gender;
    use crate::roster::parse_agent_markdown::parse_agent_markdown;
    use crate::roster::roster_agent::RosterAgent;
    use crate::setup::pick_starting_agents::pick_starting_agents;
    use crate::workspace::office_config::OfficeConfig;

    fn write_for(config: &str, time_zone: &str, agents: &Path) -> Vec<(String, bool)> {
        let config: OfficeConfig = serde_norway::from_str(config).unwrap();
        let company = read_company_facts(&config, Path::new("/work/example-shop"), Some(time_zone)).unwrap();

        write_starting_agents(agents, &company, &pick_starting_agents(&config)).unwrap()
    }

    fn read_agent(agents: &Path, id: &str) -> RosterAgent {
        let text = std::fs::read_to_string(agents.join(format!("{id}.md"))).unwrap();
        assert!(!text.contains("{{"));

        parse_agent_markdown(&text, "another-name").unwrap().0
    }

    #[test]
    fn writes_the_coordinator_and_hr_and_keeps_one_that_is_already_there() {
        let workspace = tempfile::tempdir().unwrap();
        let agents = workspace.path().join(".claude/agents");
        let write = || write_for("coordinator: {agent: pm}", "Asia/Baku", &agents);

        assert_eq!(write(), [("pm.md".to_owned(), true), ("hr.md".to_owned(), true)]);
        std::fs::write(agents.join("hr.md"), "ours").unwrap();
        assert_eq!(write(), [("pm.md".to_owned(), false), ("hr.md".to_owned(), false)]);

        assert_eq!(std::fs::read_to_string(agents.join("hr.md")).unwrap(), "ours");
        assert_eq!(read_agent(&agents, "pm").id, "pm");
    }

    #[test]
    fn leaves_a_coordinator_with_files_of_its_own_alone() {
        let workspace = tempfile::tempdir().unwrap();
        let config = "coordinator: {agent: pm, instructions: docs/pm.md}";

        assert_eq!(
            write_for(config, "Asia/Baku", workspace.path()),
            [("hr.md".to_owned(), true)]
        );
    }

    #[test]
    fn gives_an_office_home_the_master_coordinator() {
        let workspace = tempfile::tempdir().unwrap();
        let config = "{office: {name: Example Office}, coordinator: {agent: coordinator}}";

        write_for(config, "Asia/Baku", workspace.path());

        let coordinator = read_agent(workspace.path(), "coordinator");
        assert!(
            coordinator
                .instructions
                .contains("the master coordinator of Example Office")
        );
    }

    #[test]
    fn draws_everyone_a_person_of_the_companys_own_that_stays_the_same() {
        let names = |place: &str| {
            let config: OfficeConfig = serde_norway::from_str("coordinator: {agent: pm}").unwrap();
            read_company_facts(&config, Path::new("/work/example-shop"), Some(place))
                .unwrap()
                .names
        };
        let people = |company: &str| {
            let workspace = tempfile::tempdir().unwrap();
            let config = format!("{{company: {{name: {company}}}, coordinator: {{agent: pm}}}}");
            write_for(&config, "Asia/Kabul", workspace.path());

            ["pm", "hr"].map(|id| {
                let agent = read_agent(workspace.path(), id);
                let person = agent.person.unwrap();
                assert!(
                    agent
                        .instructions
                        .starts_with(&format!("You are {}, the ", person.name))
                );
                assert!(agent.instructions.contains(company));
                person
            })
        };
        let afghan = names("Asia/Kabul");
        let companies: Vec<_> = (0..20).map(|number| people(&format!("Example {number}"))).collect();

        for [coordinator, hr] in &companies {
            assert_ne!(coordinator.name, hr.name);
            for person in [coordinator, hr] {
                let fitting = match person.gender {
                    Gender::Female => &afghan.female,
                    Gender::Male => &afghan.male,
                };
                assert!(fitting.contains(&person.name));
            }
        }
        for role in 0..2 {
            assert!(companies.iter().any(|people| people[role].gender == Gender::Female));
            assert!(companies.iter().any(|people| people[role].gender == Gender::Male));
        }
        assert_eq!(people("Example 0"), companies[0]);
    }
}
