/// The `office.yml` of a new office home, which is about the office alone: each repository it gets
/// describes itself in an `office.yml` of its own. Setup adds the owner.
pub fn build_new_home_config(office_name: &str) -> String {
    format!(
        "# The office itself. Each repository in repos/ has an office.yml of its own.
office:
  name: {}

# The coordinator who talks with the owner
coordinator:
  agent: coordinator
",
        serde_json::Value::String(office_name.to_owned())
    )
}

#[cfg(test)]
mod tests {
    use super::build_new_home_config;
    use crate::workspace::constants::HOME_CONFIG_FILE;
    use crate::workspace::is_office_home::is_office_home;
    use crate::workspace::load_office_config::load_office_config;

    #[test]
    fn makes_a_home_that_keeps_any_name() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join(HOME_CONFIG_FILE);
        for name in ["office-room", "Ours: \"new\" #1", "123"] {
            std::fs::write(&file, build_new_home_config(name)).unwrap();

            let office = load_office_config(&file).unwrap().office.unwrap();

            assert_eq!(office.name.as_deref(), Some(name));
            assert_eq!(office.owner, None);
            assert!(is_office_home(folder.path()));
        }
    }
}
