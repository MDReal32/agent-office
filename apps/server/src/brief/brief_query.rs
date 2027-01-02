use serde::Deserialize;

/// Which repository's brief a request is about: the first one's when it names none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct BriefQuery {
    pub repository: Option<String>,
}
