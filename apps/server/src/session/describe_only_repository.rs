use std::path::Path;

use super::constants::ONLY_REPOSITORY_INSTRUCTIONS;

/// What the coordinator of a home's only repository is told of also being the office's master, and by
/// which `name` the owner knows them.
pub fn describe_only_repository(home: &Path, name: Option<&str>) -> String {
    let text = ONLY_REPOSITORY_INSTRUCTIONS.replace("{home}", &home.display().to_string());

    match name {
        Some(name) => format!("{text}\nYou are {name}, whoever the instructions above say the coordinator is."),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::describe_only_repository;

    #[test]
    fn names_the_home_and_who_the_owner_talks_with() {
        let text = describe_only_repository(Path::new("/office-home"), Some("Aysel"));

        assert!(text.contains("`/office-home`"));
        assert!(text.contains("You are Aysel,"));
        assert!(!describe_only_repository(Path::new("/office-home"), None).contains("You are"));
    }
}
