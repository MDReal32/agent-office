use crate::work::usage::usage_state::UsageState;
use crate::work::usage::window_level::WindowLevel;

/// Both windows in a few words, saying so when one isn't known.
pub fn describe_usage(usage: &UsageState) -> String {
    let describe = |window: Option<WindowLevel>| {
        window.map_or_else(|| "not known".to_owned(), |window| format!("{:.0}%", window.used))
    };

    format!(
        "5 hours: {}, week: {}",
        describe(usage.five_hour),
        describe(usage.weekly)
    )
}
