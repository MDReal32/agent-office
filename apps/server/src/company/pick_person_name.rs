use std::collections::HashSet;

use super::person_names::PersonNames;
use crate::floor_plan::gender::Gender;

/// A name for that gender which nobody in the office has and which wasn't `given` before, looked for
/// from the place `drawn` on, so that companies in one country don't all have the same people; it is
/// given from then on. None when they are all taken.
pub fn pick_person_name(
    names: &PersonNames,
    gender: Gender,
    drawn: usize,
    in_office: &HashSet<String>,
    given: &mut HashSet<String>,
) -> Option<String> {
    let fitting = match gender {
        Gender::Female => &names.female,
        Gender::Male => &names.male,
    };
    let name = fitting
        .iter()
        .cycle()
        .skip(drawn % fitting.len().max(1))
        .take(fitting.len())
        .find(|name| !in_office.contains(*name) && !given.contains(*name))?
        .clone();
    given.insert(name.clone());

    Some(name)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::pick_person_name;
    use crate::company::person_names::PersonNames;
    use crate::floor_plan::gender::Gender;

    #[test]
    fn gives_a_name_nobody_has_from_the_drawn_place_on_and_none_twice() {
        let names = PersonNames {
            female: vec!["Laila".to_owned(), "Zohra".to_owned(), "Zarghona".to_owned()],
            male: vec!["Najib".to_owned()],
        };
        let in_office = HashSet::from(["Laila".to_owned()]);
        let mut given = HashSet::new();
        let mut pick = |gender, drawn| pick_person_name(&names, gender, drawn, &in_office, &mut given);

        assert_eq!(pick(Gender::Male, 7).as_deref(), Some("Najib"));
        assert_eq!(pick(Gender::Male, 7), None);
        assert_eq!(pick(Gender::Female, 5).as_deref(), Some("Zarghona"));
        assert_eq!(pick(Gender::Female, 5).as_deref(), Some("Zohra"));
        assert_eq!(pick(Gender::Female, 5), None);
    }
}
