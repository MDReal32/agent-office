use serde::Deserialize;

/// First names, none of them in both lists.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersonNames {
    pub female: Vec<String>,
    pub male: Vec<String>,
}
