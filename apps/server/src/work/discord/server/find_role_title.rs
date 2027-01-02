use super::constants::ROLE_TITLES;

/// The title in a role's name, when the name is one the office gives a colleague's role: the title
/// alone, or the title after the colleague's own name.
pub fn find_role_title(name: &str) -> Option<&'static str> {
    ROLE_TITLES
        .into_iter()
        .find(|title| name == *title || name.ends_with(&format!(" ({title})")))
}

#[cfg(test)]
mod tests {
    use super::find_role_title;

    #[test]
    fn finds_a_title_alone_or_after_a_colleagues_name() {
        assert_eq!(find_role_title("Coordinator"), Some("Coordinator"));
        assert_eq!(find_role_title("QA"), Some("QA"));
        assert_eq!(find_role_title("Sam (Builder)"), Some("Builder"));
        assert_eq!(find_role_title("Kim (QA) (Reviewer)"), Some("Reviewer"));
    }

    #[test]
    fn finds_none_in_a_name_shaped_otherwise() {
        for name in [
            "Moderators",
            "Builders",
            "Sam (Designer)",
            "Sam(Builder)",
            "Builder (Sam)",
            "The planner",
        ] {
            assert_eq!(find_role_title(name), None, "{name}");
        }
    }
}
