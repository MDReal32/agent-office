use std::path::Path;

use crate::multirepo::run_git::run_git;
use crate::programs::program_error::ProgramError;
use crate::programs::program_runner::ProgramRunner;

/// Takes a submodule's section out of one of a home's git files, and says whether the file had one. Git
/// fails on a section that isn't there, so the file is asked first.
pub async fn remove_submodule_section(
    programs: &ProgramRunner,
    home: &Path,
    file: &str,
    name: &str,
) -> Result<bool, ProgramError> {
    let section = format!("submodule.{name}");
    let keys = run_git(programs, &["config", "--file", file, "--name-only", "--list"], home).await?;
    let is_in_section = |key: &str| {
        key.strip_prefix(&section)
            .and_then(|rest| rest.strip_prefix('.'))
            .is_some_and(|variable| !variable.contains('.'))
    };
    if !keys.lines().any(is_in_section) {
        return Ok(false);
    }
    let remove = ["config", "--file", file, "--remove-section", &section];
    run_git(programs, &remove, home).await?;

    Ok(true)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::remove_submodule_section;
    use crate::multirepo::constants::GITMODULES_FILE;
    use crate::programs::program_runner::ProgramRunner;
    use crate::programs::run_program::run_program;

    const CORE: &str = "[core]\n\tbare = false\n";

    const BRANCH: &str = "[branch \"main\"]\n\tremote = origin\n";

    const NAMES: [&str; 3] = ["shop", "blog", "docs"];

    /// Each of the three with the two that stay when it goes: the first, the middle and the last one.
    const POSITIONS: [(&str, [&str; 2]); 3] = [
        ("shop", ["blog", "docs"]),
        ("blog", ["shop", "docs"]),
        ("docs", ["shop", "blog"]),
    ];

    /// The sections as the office writes them when it connects a repository after the other.
    fn sections(names: &[&str]) -> String {
        names
            .iter()
            .map(|name| {
                let url = format!("https://github.com/example-org/{name}.git");
                format!("[submodule \"{name}\"]\n\tpath = repos/{name}\n\turl = {url}\n\tignore = all\n")
            })
            .collect()
    }

    /// Whether the file had the section, and what the file says afterwards.
    async fn remove_from(text: &str, name: &str) -> (bool, String) {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join(GITMODULES_FILE);
        fs::write(&file, text).unwrap();
        let programs = ProgramRunner::new(|program, args, directory| Box::pin(run_program(program, args, directory)));

        let had_one = remove_submodule_section(&programs, home.path(), GITMODULES_FILE, name)
            .await
            .unwrap();

        (had_one, fs::read_to_string(&file).unwrap())
    }

    /// Takes the first, the middle and the last of three submodules out of the file that `file_of` makes of
    /// their names, and expects the file that it makes of the two others.
    async fn assert_removes_each_of_three(file_of: impl Fn(&[&str]) -> String) {
        for (name, others) in POSITIONS {
            assert_eq!(
                remove_from(&file_of(&NAMES), name).await,
                (true, file_of(&others)),
                "without {name}"
            );
        }
    }

    #[tokio::test]
    async fn removes_each_submodule_of_a_file_that_holds_nothing_else() {
        assert_removes_each_of_three(sections).await;
        assert_eq!(
            remove_from(&sections(&["shop", "blog"]), "shop").await,
            (true, sections(&["blog"]))
        );
        assert_eq!(
            remove_from(&sections(&["shop", "blog"]), "blog").await,
            (true, sections(&["shop"]))
        );
    }

    #[tokio::test]
    async fn removes_each_submodule_that_stands_among_other_settings() {
        assert_removes_each_of_three(|names| format!("{CORE}{}{BRANCH}", sections(names))).await;
        assert_removes_each_of_three(|names| format!("{CORE}{BRANCH}{}", sections(names))).await;
        assert_removes_each_of_three(|names| format!("{}{CORE}{BRANCH}", sections(names))).await;
    }

    #[tokio::test]
    async fn removes_each_submodule_of_a_file_without_a_final_newline() {
        assert_removes_each_of_three(|names| format!("{CORE}{}{BRANCH}", sections(names)).trim_end().to_owned()).await;

        let file_of = |names: &[&str]| sections(names).trim_end().to_owned();
        assert_eq!(
            remove_from(&file_of(&NAMES), "shop").await,
            (true, file_of(&["blog", "docs"]))
        );
        assert_eq!(
            remove_from(&file_of(&NAMES), "blog").await,
            (true, file_of(&["shop", "docs"]))
        );
        assert_eq!(
            remove_from(&file_of(&NAMES), "docs").await,
            (true, sections(&["shop", "blog"]))
        );
    }

    #[tokio::test]
    async fn removes_each_submodule_of_a_file_with_windows_line_endings() {
        assert_removes_each_of_three(|names| format!("{CORE}{}{BRANCH}", sections(names)).replace('\n', "\r\n")).await;
    }

    #[tokio::test]
    async fn removes_the_only_submodule_and_leaves_what_stands_around_it() {
        for (before, after) in [("", ""), (CORE, ""), ("", BRANCH), (CORE, BRANCH)] {
            assert_eq!(
                remove_from(&format!("{before}{}{after}", sections(&["shop"])), "shop").await,
                (true, format!("{before}{after}")),
                "between {before:?} and {after:?}"
            );
        }
    }

    #[tokio::test]
    async fn removes_the_only_submodule_of_a_file_without_a_final_newline() {
        assert_eq!(
            remove_from(sections(&["shop"]).trim_end(), "shop").await,
            (true, String::new())
        );
        assert_eq!(
            remove_from(format!("{CORE}{}", sections(&["shop"])).trim_end(), "shop").await,
            (true, CORE.to_owned())
        );
    }

    #[tokio::test]
    async fn takes_only_the_submodule_of_exactly_that_name() {
        let alike = ["shop-api", "shop.api", "Shop", "my-shop"];
        let with_the_shop = ["shop-api", "shop.api", "shop", "Shop", "my-shop"];

        assert_eq!(
            remove_from(&sections(&with_the_shop), "shop").await,
            (true, sections(&alike))
        );
        assert_eq!(remove_from(&sections(&alike), "shop").await, (false, sections(&alike)));
    }

    #[tokio::test]
    async fn says_that_a_file_has_no_such_submodule_and_leaves_it_as_it_was() {
        for text in [
            String::new(),
            CORE.to_owned(),
            sections(&["blog", "docs"]),
            sections(&["blog"]).trim_end().to_owned(),
            "[submodule]\n\tactive = .\n".to_owned(),
        ] {
            assert_eq!(remove_from(&text, "shop").await, (false, text));
        }
    }

    #[tokio::test]
    async fn leaves_what_stands_above_a_submodule_and_takes_what_stands_below_its_settings() {
        let [shop, blog, docs] = NAMES.map(|name| sections(&[name]));
        let before = format!("# Sells things\n{shop}\n# Tells about the shop\n{blog}\n{docs}");

        assert_eq!(
            remove_from(&before, "shop").await,
            (true, format!("# Sells things\n{blog}\n{docs}"))
        );
        assert_eq!(
            remove_from(&before, "blog").await,
            (true, format!("# Sells things\n{shop}\n# Tells about the shop\n{docs}"))
        );
        assert_eq!(
            remove_from(&before, "docs").await,
            (
                true,
                format!("# Sells things\n{shop}\n# Tells about the shop\n{blog}\n")
            )
        );
    }
}
