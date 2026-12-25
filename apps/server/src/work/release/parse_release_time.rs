use jiff::civil::Time;

/// The time of day a setting such as `18:00` names.
pub fn parse_release_time(text: &str) -> Option<Time> {
    Time::strptime("%H:%M", text).ok()
}
