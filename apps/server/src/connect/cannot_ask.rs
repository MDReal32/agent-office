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
    #[error("Another repository is being connected right now. Try again in a moment.")]
    Busy,
    #[error("GitHub couldn't be asked: {0}")]
    Github(String),
    #[error("The office's own folder can't be read: {0}")]
    Home(String),
}
