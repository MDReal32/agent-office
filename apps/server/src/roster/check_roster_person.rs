use crate::floor_plan::checked_person::checked_person;
use crate::floor_plan::gender::Gender;
use crate::floor_plan::person::Person;

/// Why the page can't draw this person: what an agent file's person can't be, or a woman with a beard.
pub fn check_roster_person(person: &Person) -> Result<(), String> {
    checked_person(person.clone())?;
    if person.gender == Gender::Female && person.look.beard {
        return Err("a woman is drawn without a beard".to_owned());
    }

    Ok(())
}
