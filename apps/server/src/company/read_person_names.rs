use indexmap::IndexMap;

use super::constants::PERSON_NAMES;
use super::person_names::PersonNames;

pub fn read_person_names() -> Result<IndexMap<String, PersonNames>, serde_norway::Error> {
    serde_norway::from_str(PERSON_NAMES)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::read_person_names;
    use crate::company::constants::INTERNATIONAL_NAMES;

    #[test]
    fn has_no_name_twice_in_a_part_of_the_world_and_names_for_an_unknown_country() {
        let all = read_person_names().unwrap();

        assert!(all.contains_key(INTERNATIONAL_NAMES));
        for (part, names) in &all {
            let unique: HashSet<_> = names.female.iter().chain(&names.male).collect();
            assert_eq!(unique.len(), names.female.len() + names.male.len(), "{part}");
        }
    }
}
