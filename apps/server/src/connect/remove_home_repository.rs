use std::path::Path;
use std::str::FromStr;

use yaml_edit::Document;

use super::constants::REPOSITORIES_KEY;
use super::disconnect_error::DisconnectError;
use crate::setup::setup_error::SetupError;

/// Takes a repository's name out of a home's `office.yml`, keeping the rest of the file, its comments
/// included, as it was. The list goes with its last name.
pub fn remove_home_repository(config_file: &Path, name: &str) -> Result<(), DisconnectError> {
    let unreadable = |problem: String| SetupError::Read {
        file: config_file.to_path_buf(),
        problem,
    };
    let text = std::fs::read_to_string(config_file).map_err(|error| unreadable(error.to_string()))?;
    let document = Document::from_str(&text).map_err(|error| unreadable(error.to_string()))?;
    let root = document
        .as_mapping()
        .ok_or_else(|| unreadable("it is no mapping".to_owned()))?;
    let not_connected = || DisconnectError::NotConnected(name.to_owned());
    let repositories = root.get_mapping(REPOSITORIES_KEY).ok_or_else(not_connected)?;
    repositories.remove(name).ok_or_else(not_connected)?;
    if repositories.is_empty() {
        root.remove(REPOSITORIES_KEY);
    }

    std::fs::write(config_file, document.to_string()).map_err(|error| SetupError::Write {
        file: config_file.to_path_buf(),
        problem: error.to_string(),
    })?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use tempfile::TempDir;

    use super::remove_home_repository;
    use crate::connect::add_home_repository::add_home_repository;
    use crate::connect::disconnect_error::DisconnectError;
    use crate::workspace::load_office_config::load_office_config;

    const HOME: &str = "# The office itself\noffice:\n  name: Example Office\n\ncoordinator:\n  agent: coordinator\n";

    const ROOMS: &str = "rooms:\n  kitchen: [coordinator]\n";

    const NAMES: [&str; 3] = ["shop", "blog", "docs"];

    /// Each of the three with the two that stay when it goes: the first, the middle and the last one.
    const POSITIONS: [(&str, [&str; 2]); 3] = [
        ("shop", ["blog", "docs"]),
        ("blog", ["shop", "docs"]),
        ("docs", ["shop", "blog"]),
    ];

    fn write(text: &str) -> (TempDir, PathBuf) {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("office.yml");
        std::fs::write(&file, text).unwrap();

        (folder, file)
    }

    /// The list as the office writes it, a repository after the other.
    fn block(names: &[&str]) -> String {
        names
            .iter()
            .map(|name| format!("  {name}:\n    github: example-org/{name}\n"))
            .collect()
    }

    /// The list in one line.
    fn flow(names: &[&str]) -> String {
        let entries: Vec<String> = names
            .iter()
            .map(|name| format!("{name}: {{github: example-org/{name}}}"))
            .collect();

        format!("{{{}}}", entries.join(", "))
    }

    /// What the file says once the repository is out. The office must read it as before in all but that
    /// repository.
    fn remove_from(text: &str, name: &str) -> String {
        let (_folder, file) = write(text);
        let mut expected = load_office_config(&file).unwrap();
        assert!(expected.repos.shift_remove(name).is_some(), "{text}");

        remove_home_repository(&file, name).unwrap();

        let left = std::fs::read_to_string(&file).unwrap();
        assert_eq!(load_office_config(&file).unwrap(), expected, "{left}");
        left
    }

    /// Takes the first, the middle and the last of three repositories out of the file that `file_of` makes
    /// of their names, and expects the file that it makes of the two others.
    fn assert_removes_each_of_three(file_of: impl Fn(&[&str]) -> String) {
        for (name, others) in POSITIONS {
            assert_eq!(remove_from(&file_of(&NAMES), name), file_of(&others), "without {name}");
        }
    }

    #[test]
    fn removes_each_repository_of_the_list_that_ends_the_file() {
        let file_of = |names: &[&str]| format!("{HOME}repos:\n{}", block(names));

        assert_removes_each_of_three(file_of);
        assert_eq!(remove_from(&file_of(&["shop", "blog"]), "shop"), file_of(&["blog"]));
        assert_eq!(remove_from(&file_of(&["shop", "blog"]), "blog"), file_of(&["shop"]));
    }

    #[test]
    fn removes_each_repository_of_a_list_another_setting_follows() {
        assert_removes_each_of_three(|names| format!("{HOME}repos:\n{}{ROOMS}", block(names)));
        assert_removes_each_of_three(|names| format!("{HOME}repos:\n{}\n# Where they sit\n{ROOMS}", block(names)));
    }

    #[test]
    fn removes_each_repository_of_a_list_that_starts_the_file() {
        assert_removes_each_of_three(|names| format!("repos:\n{}{HOME}", block(names)));
    }

    #[test]
    fn removes_each_repository_of_a_file_without_a_final_newline() {
        assert_removes_each_of_three(|names| format!("{HOME}repos:\n{}", block(names)).trim_end().to_owned());
    }

    #[test]
    fn removes_each_repository_of_a_file_with_windows_line_endings() {
        assert_removes_each_of_three(|names| format!("{HOME}repos:\n{}{ROOMS}", block(names)).replace('\n', "\r\n"));
    }

    #[test]
    fn removes_each_repository_of_a_list_in_one_line() {
        assert_removes_each_of_three(|names| format!("{HOME}repos: {}\n", flow(names)));
        assert_removes_each_of_three(|names| format!("{HOME}repos: {}\n{ROOMS}", flow(names)));
    }

    #[test]
    fn removes_each_repository_whatever_way_its_name_and_address_are_written() {
        let entries = [
            ("shop", "  \"shop\":\n    github: example-org/shop\n"),
            ("blog", "  'blog':\n    github: \"example-org/blog\"\n"),
            ("docs", "  docs: {github: example-org/docs}\n"),
        ];
        let file_of = |names: &[&str]| {
            let list: String = entries
                .iter()
                .filter(|(name, _)| names.contains(name))
                .map(|(_, lines)| *lines)
                .collect();

            format!("{HOME}repos:\n{list}{ROOMS}")
        };

        assert_removes_each_of_three(file_of);
    }

    #[test]
    fn leaves_the_comment_above_a_repository_and_takes_the_one_on_its_own_lines() {
        let file_of = |names: &[&str]| {
            let list: String = NAMES
                .iter()
                .map(|name| {
                    let above = format!("  # About the {name}\n");
                    if !names.contains(name) {
                        return above;
                    }
                    format!("{above}  {name}: # ours\n    github: example-org/{name} # the {name}'s\n")
                })
                .collect();

            format!("{HOME}# By their folder's name\nrepos: # all of them\n{list}{ROOMS}")
        };

        assert_removes_each_of_three(file_of);
    }

    #[test]
    fn leaves_a_list_with_empty_lines_between_its_repositories_readable() {
        let [shop, blog, docs] = NAMES.map(|name| block(&[name]));
        let before = format!("{HOME}repos:\n{shop}\n{blog}\n{docs}{ROOMS}");

        assert_eq!(
            remove_from(&before, "shop"),
            format!("{HOME}repos:\n\n{blog}\n{docs}{ROOMS}")
        );
        assert_eq!(
            remove_from(&before, "blog"),
            format!("{HOME}repos:\n{shop}\n{docs}{ROOMS}")
        );
        assert_eq!(
            remove_from(&before, "docs"),
            format!("{HOME}repos:\n{shop}\n{blog}\n{ROOMS}")
        );
    }

    #[test]
    fn takes_only_the_repository_of_exactly_that_name() {
        let file_of = |names: &[&str]| format!("{HOME}repos:\n{}", block(names));

        assert_eq!(
            remove_from(&file_of(&["shop-api", "shop", "my-shop"]), "shop"),
            file_of(&["shop-api", "my-shop"])
        );
    }

    #[test]
    fn removes_the_list_with_its_only_repository_and_leaves_what_stands_around_it() {
        let spaced_rooms = format!("\n# Where they sit\n{ROOMS}");
        for (before, after) in [(HOME, ""), (HOME, ROOMS), (HOME, spaced_rooms.as_str()), ("", HOME)] {
            for list in [
                format!("repos:\n{}", block(&["shop"])),
                format!("repos: {}\n", flow(&["shop"])),
            ] {
                assert_eq!(
                    remove_from(&format!("{before}{list}{after}"), "shop"),
                    format!("{before}{after}"),
                    "{list} before {after:?}"
                );
            }
        }
    }

    #[test]
    fn removes_the_list_with_its_only_repository_from_a_file_without_a_final_newline() {
        let before = format!("{HOME}repos:\n{}", block(&["shop"]));

        assert_eq!(remove_from(before.trim_end(), "shop"), HOME.trim_end());
    }

    #[test]
    fn removes_the_list_with_its_only_repository_and_leaves_the_comment_above_the_list() {
        let above = format!("{HOME}\n# By their folder's name\n");
        let list = "repos:\n  # Tells about the shop\n  blog:\n    github: example-org/blog # the newest\n";

        assert_eq!(remove_from(&format!("{above}{list}"), "blog"), above);
    }

    #[test]
    fn gives_the_file_back_as_it_was_before_the_repositories_were_connected() {
        let shop = block(&["shop"]);
        for before in [
            HOME.to_owned(),
            HOME.trim_end().to_owned(),
            format!("{HOME}{ROOMS}"),
            format!("{HOME}repos:\n{shop}"),
            format!("{HOME}repos:\n{shop}").trim_end().to_owned(),
            format!("{HOME}repos:\n{shop}{ROOMS}"),
            format!("{HOME}repos:\n{shop}\n# Where they sit\n{ROOMS}"),
            format!("repos:\n{shop}{HOME}"),
            format!("{HOME}repos:\n  # Sells things\n  shop:\n    github: example-org/shop # the oldest\n"),
            format!("{HOME}repos: {}\n", flow(&["shop"])),
            format!("{HOME}repos:\n{shop}{ROOMS}").replace('\n', "\r\n"),
        ] {
            let (_folder, file) = write(&before);
            add_home_repository(&file, "blog", "example-org/blog").unwrap();
            let with_blog = std::fs::read_to_string(&file).unwrap();
            add_home_repository(&file, "docs", "example-org/docs").unwrap();
            let connected: Vec<String> = load_office_config(&file).unwrap().repos.into_keys().collect();
            assert_eq!(connected[connected.len() - 2..], ["blog", "docs"], "{before}");

            remove_home_repository(&file, "docs").unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), with_blog);

            remove_home_repository(&file, "blog").unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
        }
    }

    #[test]
    fn refuses_a_name_the_office_does_not_have_and_changes_nothing() {
        for before in [format!("{HOME}repos:\n{}", block(&["shop"])), HOME.to_owned()] {
            let (_folder, file) = write(&before);

            let refused = remove_home_repository(&file, "blog").unwrap_err();

            assert!(
                matches!(&refused, DisconnectError::NotConnected(name) if name == "blog"),
                "{refused}"
            );
            assert_eq!(std::fs::read_to_string(&file).unwrap(), before);
        }
    }
}
