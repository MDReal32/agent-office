use serde::Deserialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WorkChange {
    Pause,
    Resume,
    Cancel,
    First,
    Usual,
    Last,
}
