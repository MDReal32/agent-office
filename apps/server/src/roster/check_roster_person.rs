use super::constants::AGENT_NAME_MAX_LENGTH;
use crate::floor_plan::checked_person::checked_person;
use crate::floor_plan::gender::Gender;
use crate::floor_plan::person::Person;
use crate::validation::is_blank::is_blank;
use crate::validation::require_at_most::require_at_most;

/// Why the page can't draw this person: what an agent file's person can't be, a name that
/// doesn't show or is too long, or a woman with a beard.
pub fn check_roster_person(person: &Person) -> Result<(), String> {
    checked_person(person.clone())?;
    if is_blank(&person.name) {
        return Err("person.name: must not be empty".to_owned());
    }
    require_at_most("person.name", &person.name, AGENT_NAME_MAX_LENGTH)?;
    if person.gender == Gender::Female && person.look.beard {
        return Err("a woman is drawn without a beard".to_owned());
    }

    Ok(())
}
