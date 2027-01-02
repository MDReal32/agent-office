use std::path::Path;

use super::constants::{HOME_CONFIG_FILE, HOME_KEY, OFFICE_KEY};

/// Whether `directory` is an office home. It looks for the keys alone, so a home whose `office.yml` is
/// wrong elsewhere is still one, and its problem is named.
pub fn is_office_home(directory: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(directory.join(HOME_CONFIG_FILE)) else {
        return false;
    };

    text.lines()
        .filter_map(|line| line.strip_prefix(HOME_KEY).or_else(|| line.strip_prefix(OFFICE_KEY)))
        .any(|rest| rest.trim_start().starts_with(':'))
}

#[cfg(test)]
mod tests {
    use super::is_office_home;
    use crate::workspace::constants::HOME_CONFIG_FILE;

    #[test]
    fn knows_a_home_from_another_programs_file_of_the_same_name() {
        let folder = tempfile::tempdir().unwrap();
        let is_home_with = |text: &str| {
            std::fs::write(folder.path().join(HOME_CONFIG_FILE), text).unwrap();
            is_office_home(folder.path())
        };

        assert!(!is_office_home(folder.path()));
        for text in [
            "multirepo: {}\n",
            "# Ours\nmultirepo:\n  main: repos/shop\nrooms: [",
            "office:\n  name: Example\n",
        ] {
            assert!(is_home_with(text), "{text}");
        }
        for text in [
            "",
            "coordinator:\n  agent: pm\n",
            "other:\n  multirepo: {}\n",
            "multirepository: 1\n",
            "officers: 1\n",
        ] {
            assert!(!is_home_with(text), "{text}");
        }
    }
}
