use super::project_history::ProjectHistory;

/// A repository's history as a study reads it, headed by its folder in a home.
pub fn describe_project_history(history: &ProjectHistory) -> Vec<String> {
    let heading = (!history.folder.is_empty()).then(|| format!("The repository in {}:", history.folder));
    let known = [
        ("repository", "The repository on GitHub", &history.repository),
        ("commits", "Its newest commits", &history.commits),
        ("issues", "Its open issues", &history.issues),
    ]
    .map(|(tag, name, text)| match text {
        Some(text) => format!("{name}:\n<{tag}>\n{text}\n</{tag}>"),
        None => format!("{name}: not known."),
    });

    heading.into_iter().chain(known).collect()
}

#[cfg(test)]
mod tests {
    use super::describe_project_history;
    use crate::brief::project_history::ProjectHistory;

    #[test]
    fn says_which_repository_of_a_home_a_history_is_of() {
        let history = ProjectHistory {
            folder: "repos/shop".to_owned(),
            commits: Some("2026-12-28 feat: sell tea".to_owned()),
            ..ProjectHistory::default()
        };

        let described = describe_project_history(&history);

        assert_eq!(described[0], "The repository in repos/shop:");
        assert_eq!(
            described[2],
            "Its newest commits:\n<commits>\n2026-12-28 feat: sell tea\n</commits>"
        );
        assert_eq!(described[3], "Its open issues: not known.");
        assert_eq!(describe_project_history(&ProjectHistory::default()).len(), 3);
    }
}
