use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ReviewReason {
    pub problem: String,
    pub rule: String,
    pub file: String,
}
