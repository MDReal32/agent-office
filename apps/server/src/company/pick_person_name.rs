use super::person_names::PersonNames;
use crate::floor_plan::gender::Gender;

/// A name for that gender which isn't taken, looked for from the place `drawn` on, so that companies in
/// one country don't all have the same people. None when they are all taken.
pub fn pick_person_name(
    names: &PersonNames,
    gender: Gender,
    drawn: usize,
    is_taken: impl Fn(&str) -> bool,
) -> Option<String> {
    let fitting = match gender {
        Gender::Female => &names.female,
        Gender::Male => &names.male,
    };
    fitting
        .iter()
        .cycle()
        .skip(drawn % fitting.len().max(1))
        .take(fitting.len())
        .find(|name| !is_taken(name))
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::pick_person_name;
    use crate::company::person_names::PersonNames;
    use crate::floor_plan::gender::Gender;

    #[test]
    fn gives_a_name_that_is_not_taken_from_the_drawn_place_on() {
        let names = PersonNames {
            female: vec!["Laila".to_owned(), "Zohra".to_owned(), "Zarghona".to_owned()],
            male: vec!["Najib".to_owned()],
        };
        let pick =
            |gender, drawn, taken: &[&str]| pick_person_name(&names, gender, drawn, |name| taken.contains(&name));

        assert_eq!(pick(Gender::Male, 7, &[]).as_deref(), Some("Najib"));
        assert_eq!(pick(Gender::Male, 7, &["Najib"]), None);
        assert_eq!(pick(Gender::Female, 5, &["Laila"]).as_deref(), Some("Zarghona"));
        assert_eq!(
            pick(Gender::Female, 5, &["Laila", "Zarghona"]).as_deref(),
            Some("Zohra")
        );
    }
}
