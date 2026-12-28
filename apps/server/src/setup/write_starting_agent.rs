use std::collections::HashSet;

use crate::company::company_facts::CompanyFacts;
use crate::roster::fill_agent_template::fill_agent_template;
use crate::roster::format_agent_file::format_agent_file;
use crate::roster::parse_agent_markdown::parse_agent_markdown;

/// The text of the agent file `id` for this company, from the `template` the office ships: with a
/// person drawn for it, whose name nobody was `given` before.
pub fn write_starting_agent(
    template: &str,
    id: &str,
    company: &CompanyFacts,
    given: &mut HashSet<String>,
) -> Result<String, String> {
    let (mut agent, frontmatter) = parse_agent_markdown(template, id)?;
    id.clone_into(&mut agent.id);
    let seed = format!("{} {id}", company.company);
    let filled = fill_agent_template(agent, &seed, company, &HashSet::new(), given)?;

    format_agent_file(&filled, &frontmatter).map_err(|error| error.to_string())
}
