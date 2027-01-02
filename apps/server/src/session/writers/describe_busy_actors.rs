use crate::floor_plan::occupant::Occupant;

/// Names each working actor the way the office shows it, by the person at its desk with its id beside
/// it, such as `Elvin (devops-engineer) is working`, and by its id alone when no person plays it.
pub fn describe_busy_actors(actor_ids: &[String], occupants: &[Occupant]) -> Vec<String> {
    actor_ids
        .iter()
        .map(|actor_id| {
            let person = occupants
                .iter()
                .find(|occupant| occupant.id == *actor_id)
                .and_then(|occupant| occupant.person.as_ref());
            person.map_or_else(
                || format!("{actor_id} is working"),
                |person| format!("{} ({actor_id}) is working", person.name),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::describe_busy_actors;
    use crate::floor_plan::gender::Gender;
    use crate::floor_plan::hair_style::HairStyle;
    use crate::floor_plan::occupant::Occupant;
    use crate::floor_plan::occupant_kind::OccupantKind;
    use crate::floor_plan::person::Person;
    use crate::floor_plan::person_look::PersonLook;

    fn occupant(id: &str, person: Option<Person>) -> Occupant {
        Occupant {
            id: id.to_owned(),
            kind: OccupantKind::Agent,
            room_id: "management".to_owned(),
            department: None,
            person,
            hiring: None,
            coordination: None,
            repository: None,
        }
    }

    #[test]
    fn names_an_actor_by_the_person_at_its_desk_or_by_its_id() {
        let nurlan = Person {
            name: "Nurlan".to_owned(),
            gender: Gender::Male,
            look: PersonLook {
                skin: "#d8a47f".to_owned(),
                hair: HairStyle::Curly,
                hair_color: "#2b1b12".to_owned(),
                top: "#d97757".to_owned(),
                bottom: "#334155".to_owned(),
                glasses: false,
                beard: false,
            },
        };
        let occupants = [occupant("session-464ad7ab", Some(nurlan)), occupant("Explore", None)];

        assert_eq!(
            describe_busy_actors(
                &["session-464ad7ab", "Explore", "qa-e2e"].map(str::to_owned),
                &occupants
            ),
            [
                "Nurlan (session-464ad7ab) is working",
                "Explore is working",
                "qa-e2e is working"
            ]
        );
    }
}
