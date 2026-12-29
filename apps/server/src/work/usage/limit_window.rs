use serde::Deserialize;

/// One of the plan's two windows, as a request names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LimitWindow {
    FiveHour,
    Weekly,
}
