use std::collections::HashSet;

use super::agent_template_files::AgentTemplateFiles;
use super::constants::EVERY_TEMPLATE_INSTRUCTIONS;
use super::fill_agent_template::fill_agent_template;
use super::parse_agent_markdown::parse_agent_markdown;
use super::roster_agent::RosterAgent;
use crate::company::company_facts::CompanyFacts;

/// The agents a founder can start a new one from, in the order of their departments, written for
/// `company`. Each has the instructions of its role, then those every role shares, and a person
/// drawn for the company, whose name nobody in the office has while one is left.
pub fn list_agent_templates(
    company: &CompanyFacts,
    names_in_office: &HashSet<String>,
) -> Result<Vec<RosterAgent>, String> {
    let mut templates = AgentTemplateFiles::iter()
        .map(|file_name| {
            let file = AgentTemplateFiles::get(&file_name)
                .map(|file| file.data)
                .unwrap_or_default();
            let (mut agent, _) = parse_agent_markdown(&String::from_utf8_lossy(&file), &file_name)
                .map_err(|reason| describe_problem(&file_name, &reason))?;
            agent.instructions = format!("{}\n\n{EVERY_TEMPLATE_INSTRUCTIONS}", agent.instructions.trim_end());

            Ok(agent)
        })
        .collect::<Result<Vec<_>, String>>()?;
    templates.sort_by(|one, other| (&one.department, &one.id).cmp(&(&other.department, &other.id)));

    let mut names_given = HashSet::new();
    templates
        .into_iter()
        .map(|template| {
            let id = template.id.clone();
            let seed = format!("{} {id}", company.company);
            fill_agent_template(template, &seed, company, names_in_office, &mut names_given)
                .map_err(|reason| describe_problem(&id, &reason))
        })
        .collect()
}

fn describe_problem(template: &str, reason: &str) -> String {
    format!("the agent template {template} is not valid: {reason}")
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::path::Path;

    use super::list_agent_templates;
    use crate::company::read_company_facts::read_company_facts;
    use crate::company::read_person_names::read_person_names;
    use crate::roster::agent_template_files::AgentTemplateFiles;
    use crate::roster::is_roster_id::is_roster_id;
    use crate::roster::roster_agent::RosterAgent;
    use crate::workspace::office_config::OfficeConfig;

    fn templates_in(time_zone: &str, names_in_office: &[&str]) -> Vec<RosterAgent> {
        let config: OfficeConfig = serde_norway::from_str("coordinator: {agent: pm}").unwrap();
        let company = read_company_facts(&config, Path::new("/work/example-shop"), Some(time_zone)).unwrap();

        list_agent_templates(
            &company,
            &names_in_office.iter().map(|name| (*name).to_owned()).collect(),
        )
        .unwrap()
    }

    fn names(templates: &[RosterAgent]) -> HashSet<&str> {
        templates
            .iter()
            .filter_map(|template| template.person.as_ref())
            .map(|person| person.name.as_str())
            .collect()
    }

    #[test]
    fn every_template_is_a_whole_agent_that_can_be_hired_as_it_is() {
        let templates = templates_in("Asia/Baku", &[]);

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
            let name = &template.person.as_ref().unwrap().name;
            assert!(template.instructions.starts_with(&format!("You are {name}, ")), "{id}");
            assert!(template.instructions.contains("## What you hand back"), "{id}");
            assert!(!template.instructions.contains("{{"), "{id}");
        }
    }

    #[test]
    fn no_two_templates_share_a_persons_name_and_none_takes_one_from_the_office() {
        let templates = templates_in("Asia/Baku", &["Orkhan", "Nadia"]);

        let names = names(&templates);
        assert_eq!(names.len(), templates.len());
        assert!(!names.contains("Orkhan") && !names.contains("Nadia"));
    }

    #[test]
    fn lists_them_all_in_an_office_that_uses_most_names_or_every_one() {
        let known = read_person_names().unwrap().swap_remove("azerbaijani").unwrap();
        let everybody: Vec<&str> = known.female.iter().chain(&known.male).map(String::as_str).collect();
        let most = &everybody[..everybody.len() - 5];

        let templates = templates_in("Asia/Baku", most);

        assert_eq!(templates.len(), AgentTemplateFiles::iter().count());
        assert!(names(&templates).is_disjoint(&most.iter().copied().collect()));
        assert_eq!(templates_in("Asia/Baku", &everybody).len(), templates.len());
    }

    #[test]
    fn draws_no_two_people_alike() {
        let looks: HashSet<String> = templates_in("Asia/Baku", &[])
            .iter()
            .map(|template| serde_json::to_string(&template.person.as_ref().unwrap().look).unwrap())
            .collect();

        assert_eq!(looks.len(), AgentTemplateFiles::iter().count());
    }

    #[test]
    fn writes_them_for_the_country_the_company_is_in() {
        let in_baku = templates_in("Asia/Baku", &[]);
        let in_kabul = templates_in("Asia/Kabul", &[]);

        assert!(
            names(&in_baku)
                .iter()
                .any(|name| ["Orkhan", "Nadia", "Elvin", "Aysel"].contains(name))
        );
        assert!(names(&in_baku).is_disjoint(&names(&in_kabul)));
        let finance = in_kabul
            .iter()
            .find(|template| template.id == "finance-analyst")
            .unwrap();
        assert!(finance.instructions.contains("Afghan Afghani (AFN)"));
        assert!(finance.instructions.contains("example-shop works from Afghanistan"));
    }
}
