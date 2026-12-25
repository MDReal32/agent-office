use super::window_level::WindowLevel;

/// What the office knows of the plan's usage. A window nobody has read is None, never 0%.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UsageState {
    pub five_hour: Option<WindowLevel>,
    pub weekly: Option<WindowLevel>,
    /// When Claude Code last said the plan has no windows, as an API key has none.
    pub no_windows_read_at: Option<i64>,
    /// Until when Claude itself refuses more work, for a limit the windows don't show.
    pub limited_until: Option<i64>,
}
