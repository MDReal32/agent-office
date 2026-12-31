/// Why there is no repository to ask the owner about, each said to them.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CannotAsk {
    #[error("Several repositories are called that: {}. Which one do you mean?", .0.join(", "))]
    Several(Vec<String>),
    #[error("I see no repository called “{wanted}”, but there is {}. Is it one of these?", .similar.join(", "))]
    OnlySimilar { wanted: String, similar: Vec<String> },
    #[error(
        "I see no repository called “{0}” with this machine's GitHub account. If you meant something else, tell me in a few more words."
    )]
    Unknown(String),
    #[error("{0} is connected already.")]
    Connected(String),
    #[error("{0} is archived on GitHub, so nothing can be changed in it.")]
    Archived(String),
    #[error("This machine's GitHub account may only read {0}, so we couldn't open pull requests there.")]
    ReadOnly(String),
    #[error("This office belongs to its one repository, which can't be disconnected from it.")]
    NotHome,
    #[error("{0} is the repository this office was made from, so it can't be disconnected.")]
    Main(String),
    #[error("No repository called “{name}” is connected to this office. {}", list_connected(.connected))]
    NotConnected { name: String, connected: Vec<String> },
    #[error("Another repository is being connected or disconnected right now. Try again in a moment.")]
    Busy,
    #[error("The office page still asks about {0}. Answer that window first, then tell me again.")]
    Unanswered(String),
    #[error("GitHub couldn't be asked: {0}")]
    Github(String),
    #[error("The office's own folder can't be read: {0}")]
    Home(String),
    #[error("The office's records can't be read: {0}")]
    Records(String),
}

fn list_connected(connected: &[String]) -> String {
    if connected.is_empty() {
        return "No repository here can be disconnected.".to_owned();
    }

    format!("Connected are: {}.", connected.join(", "))
}

#[cfg(test)]
mod tests {
    use super::CannotAsk;

    #[test]
    fn names_the_connected_repositories_when_the_wanted_one_is_not_among_them() {
        let refusal = CannotAsk::NotConnected {
            name: "docs".to_owned(),
            connected: vec!["shop".to_owned(), "blog".to_owned()],
        };

        assert_eq!(
            refusal.to_string(),
            "No repository called “docs” is connected to this office. Connected are: shop, blog."
        );
    }

    #[test]
    fn says_that_nothing_can_be_disconnected_when_no_repository_is_connected() {
        let refusal = CannotAsk::NotConnected {
            name: "docs".to_owned(),
            connected: Vec::new(),
        };

        assert_eq!(
            refusal.to_string(),
            "No repository called “docs” is connected to this office. No repository here can be disconnected."
        );
    }
}
