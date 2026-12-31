use std::collections::HashSet;

use super::draw_person::draw_person;
use super::roster_agent::RosterAgent;
use crate::company::company_facts::CompanyFacts;
use crate::company::company_variables::company_variables;
use crate::company::fill_variables::fill_variables;

/// The template as this company would write it: with a person drawn for `seed`, whose name people have
/// there and nobody `in_office` has while one is left, and every variable in its description and instructions filled in.
pub fn fill_agent_template(
    mut template: RosterAgent,
    seed: &str,
    facts: &CompanyFacts,
    in_office: &HashSet<String>,
    given: &mut HashSet<String>,
) -> Result<RosterAgent, String> {
    let person =
        draw_person(seed, &facts.names, in_office, given).ok_or("the office knows no names for people there")?;
    let variables = company_variables(facts, &person.name);
    template.description = fill_variables(&template.description, &variables)?;
    template.instructions = fill_variables(&template.instructions, &variables)?;

    template.person = Some(person);

    Ok(template)
}
