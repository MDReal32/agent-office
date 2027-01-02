use serde::Deserialize;

/// The hours the owner isn't disturbed in, as `HH:MM` in the company's time zone. They may go over
/// midnight, and the same time twice means there are none.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct QuietHours {
    pub from: String,
    pub to: String,
}

impl Default for QuietHours {
    fn default() -> Self {
        Self {
            from: "00:00".to_owned(),
            to: "09:00".to_owned(),
        }
    }
}
