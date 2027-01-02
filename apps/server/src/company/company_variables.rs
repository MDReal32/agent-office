use super::company_facts::CompanyFacts;
use super::constants::NAME_VARIABLE;

/// What each variable in the text of an agent the office ships stands for, `person_name` being the
/// agent's own.
pub fn company_variables<'a>(facts: &'a CompanyFacts, person_name: &'a str) -> [(&'static str, &'a str); 8] {
    [
        (NAME_VARIABLE, person_name),
        ("company", &facts.company),
        ("country", &facts.country),
        ("market", &facts.market),
        ("language", &facts.language),
        ("currency", &facts.currency),
        ("time-zone", &facts.time_zone),
        ("weekend", &facts.weekend),
    ]
}
