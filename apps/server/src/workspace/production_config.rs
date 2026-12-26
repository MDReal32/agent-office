use serde::Deserialize;

/// The project's running product, which the office looks at every minute to tell the owner when it's
/// down.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct ProductionConfig {
    pub url: String,
    /// How long it must fail in a row before the owner hears of it.
    #[serde(default = "default_down_after_minutes")]
    pub down_after_minutes: u32,
}

fn default_down_after_minutes() -> u32 {
    3
}
