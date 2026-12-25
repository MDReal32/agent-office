use std::collections::HashSet;

use super::person_names::PersonNames;
use crate::floor_plan::gender::Gender;

/// A name for that gender which nobody in the office has and which wasn't `given` before; it is given
/// from then on. When the office has used them all up, one that wasn't given yet, and at last the first.
pub fn pick_person_name(
    names: &PersonNames,
    gender: Gender,
    in_office: &HashSet<String>,
    given: &mut HashSet<String>,
) -> Option<String> {
    let fitting = match gender {
        Gender::Female => &names.female,
        Gender::Male => &names.male,
    };
    let is_new = |name: &&String| !given.contains(*name);
    let name = fitting
        .iter()
        .filter(is_new)
        .find(|name| !in_office.contains(*name))
        .or_else(|| fitting.iter().find(is_new))
        .or_else(|| fitting.first())?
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
    fn prefers_a_name_nobody_has_and_repeats_one_only_at_the_end() {
        let names = PersonNames {
            female: vec!["Laila".to_owned(), "Zohra".to_owned()],
            male: vec!["Najib".to_owned()],
        };
        let in_office = HashSet::from(["Laila".to_owned()]);
        let mut given = HashSet::new();
        let mut pick = |gender| pick_person_name(&names, gender, &in_office, &mut given).unwrap();

        assert_eq!(pick(Gender::Male), "Najib");
        assert_eq!(pick(Gender::Female), "Zohra");
        assert_eq!(pick(Gender::Female), "Laila");
        assert_eq!(pick(Gender::Female), "Laila");
    }
}
