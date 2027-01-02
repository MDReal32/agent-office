use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RuleCheck {
    pub rule: String,
    pub is_kept: bool,
}
