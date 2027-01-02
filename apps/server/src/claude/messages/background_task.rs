use serde::Deserialize;

/// A task running in a session's background. `ambient` ones are Claude Code's own watchers, not work.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BackgroundTask {
    #[serde(default)]
    pub ambient: bool,
}
