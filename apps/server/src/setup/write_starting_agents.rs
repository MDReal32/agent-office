use std::path::Path;

use super::setup_error::SetupError;
use super::starting_agents::StartingAgents;
use crate::company::company_facts::CompanyFacts;
use crate::company::company_variables::company_variables;
use crate::company::fill_variables::fill_variables;

/// Writes the office's starting agents into the workspace's agents folder, their variables filled in
/// for its company and each with a woman's name people have there, leaving a file of the same
/// name that is already there as it is: from then on it is the workspace's own. Answers each file with
/// whether it was written.
pub fn write_starting_agents(
    agents_directory: &Path,
    company: &CompanyFacts,
) -> Result<Vec<(String, bool)>, SetupError> {
    StartingAgents::iter()
        .zip(&company.names.female)
        .map(|(name, person_name)| {
            let file = agents_directory.join(name.as_ref());
            if file.exists() {
                return Ok((name.into_owned(), false));
            }
            let failed = |error: std::io::Error| SetupError::Write {
                file: file.clone(),
                problem: error.to_string(),
            };
            let template = StartingAgents::get(&name).map(|agent| agent.data).unwrap_or_default();
            let text = fill_variables(
                &String::from_utf8_lossy(&template),
                &company_variables(company, person_name),
            )
            .map_err(SetupError::StartingAgents)?;
            std::fs::create_dir_all(agents_directory).map_err(failed)?;
            std::fs::write(&file, text).map_err(failed)?;

            Ok((name.into_owned(), true))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::write_starting_agents;
    use crate::company::company_facts::CompanyFacts;
    use crate::company::read_company_facts::read_company_facts;
    use crate::roster::parse_agent_markdown::parse_agent_markdown;
    use crate::workspace::office_config::OfficeConfig;

    fn company_in(time_zone: &str) -> CompanyFacts {
        let config: OfficeConfig = serde_norway::from_str("coordinator: {agent: pm}").unwrap();

        read_company_facts(&config, Path::new("/work/example-shop"), Some(time_zone)).unwrap()
    }

    #[test]
    fn writes_hr_and_keeps_an_agent_that_is_already_there() {
        let workspace = tempfile::tempdir().unwrap();
        let agents = workspace.path().join(".claude/agents");
        let company = company_in("Asia/Baku");

        assert_eq!(
            write_starting_agents(&agents, &company).unwrap(),
            [("hr.md".to_owned(), true)]
        );
        std::fs::write(agents.join("hr.md"), "ours").unwrap();
        assert_eq!(
            write_starting_agents(&agents, &company).unwrap(),
            [("hr.md".to_owned(), false)]
        );

        assert_eq!(std::fs::read_to_string(agents.join("hr.md")).unwrap(), "ours");
    }

    #[test]
    fn names_hr_as_people_are_named_where_the_company_is() {
        let workspace = tempfile::tempdir().unwrap();

        write_starting_agents(workspace.path(), &company_in("Asia/Kabul")).unwrap();

        let text = std::fs::read_to_string(workspace.path().join("hr.md")).unwrap();
        let (hr, _) = parse_agent_markdown(&text, "hr").unwrap();
        assert_eq!(hr.person.unwrap().name, "Zarghona");
        assert!(
            hr.instructions
                .starts_with("You are Zarghona, the HR of example-shop's agent office")
        );
        assert!(hr.instructions.contains("Afghanistan"));
        assert!(!text.contains("{{"));
    }
}
