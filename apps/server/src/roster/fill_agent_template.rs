use std::collections::HashSet;

use super::roster_agent::RosterAgent;
use crate::company::company_facts::CompanyFacts;
use crate::company::company_variables::company_variables;
use crate::company::fill_variables::fill_variables;
use crate::company::pick_person_name::pick_person_name;

/// The template as this company would write it: its person has a name people have there and nobody
/// `in_office` has, and every variable in its description and instructions is filled in.
pub fn fill_agent_template(
    mut template: RosterAgent,
    facts: &CompanyFacts,
    in_office: &HashSet<String>,
    given: &mut HashSet<String>,
) -> Result<RosterAgent, String> {
    let person = template.person.as_mut().ok_or("person: is required")?;
    person.name =
        pick_person_name(&facts.names, person.gender, in_office, given).ok_or("the office has no name to give")?;
    let variables = company_variables(facts, &person.name);
    template.description = fill_variables(&template.description, &variables)?;
    template.instructions = fill_variables(&template.instructions, &variables)?;

    Ok(template)
}
