use std::collections::HashSet;

use sha2::{Digest, Sha256};

use super::generate_look::generate_look;
use crate::company::person_names::PersonNames;
use crate::company::pick_person_name::pick_person_name;
use crate::floor_plan::gender::Gender;
use crate::floor_plan::person::Person;

/// Who an agent the office ships is: a gender, a name that fits it and a look. The same `seed` always
/// draws the same person, unless somebody `in_office` has the name or it was `given` before. When no
/// name is left for the gender, the person gets the other one. When none is left at all, a name that was
/// given is given again, and in an office that uses them all two people share one. None without names.
pub fn draw_person(
    seed: &str,
    names: &PersonNames,
    in_office: &HashSet<String>,
    given: &mut HashSet<String>,
) -> Option<Person> {
    let person = draw_with(seed, names, |name| in_office.contains(name) || given.contains(name))
        .or_else(|| draw_with(seed, names, |name| in_office.contains(name)))
        .or_else(|| draw_with(seed, names, |_| false))?;
    given.insert(person.name.clone());

    Some(person)
}

fn draw_with(seed: &str, names: &PersonNames, is_taken: impl Fn(&str) -> bool) -> Option<Person> {
    let drawn = Sha256::digest(format!("person {seed}").as_bytes());
    let genders = if drawn[0] % 2 == 0 {
        [Gender::Female, Gender::Male]
    } else {
        [Gender::Male, Gender::Female]
    };

    genders.into_iter().find_map(|gender| {
        pick_person_name(names, gender, usize::from(drawn[1]), &is_taken).map(|name| Person {
            name,
            gender,
            look: generate_look(seed, gender),
        })
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::draw_person;
    use crate::company::person_names::PersonNames;
    use crate::floor_plan::gender::Gender;

    fn names() -> PersonNames {
        PersonNames {
            female: vec!["Maya".to_owned(), "Nina".to_owned(), "Sara".to_owned()],
            male: vec!["Leo".to_owned(), "Adam".to_owned(), "Max".to_owned()],
        }
    }

    #[test]
    fn draws_the_same_person_for_one_seed_and_both_genders_over_many() {
        let draw = |seed: &str| draw_person(seed, &names(), &HashSet::new(), &mut HashSet::new()).unwrap();
        let people: Vec<_> = (0..40).map(|seed| draw(&format!("agent {seed}"))).collect();

        assert_eq!(draw("agent 0"), people[0]);
        let drawn_names: HashSet<_> = people.iter().map(|person| &person.name).collect();
        assert_eq!(drawn_names.len(), 6);
        for gender in [Gender::Female, Gender::Male] {
            assert!(people.iter().filter(|person| person.gender == gender).count() > 10);
        }
    }

    #[test]
    fn gives_everyone_a_name_of_their_own_and_shares_one_only_when_none_is_left() {
        let in_office = HashSet::from(["Maya".to_owned()]);
        let mut given = HashSet::new();
        let mut draw = |seed: usize| draw_person(&format!("agent {seed}"), &names(), &in_office, &mut given);
        let people: Vec<_> = (0..5).map(|seed| draw(seed).unwrap()).collect();

        for person in &people {
            assert_eq!(names().female.contains(&person.name), person.gender == Gender::Female);
        }
        assert_eq!(
            people.iter().map(|person| &person.name).collect::<HashSet<_>>().len(),
            5
        );
        assert_ne!(draw(5).unwrap().name, "Maya", "somebody in the office has it");

        let everybody = names().female.into_iter().chain(names().male).collect();
        assert!(draw_person("agent 0", &names(), &everybody, &mut HashSet::new()).is_some());
    }
}
