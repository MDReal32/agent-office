use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FoundBug {
    pub title: String,
    pub steps: String,
    pub expected: String,
    pub actual: String,
}
