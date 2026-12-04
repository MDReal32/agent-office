use std::collections::BTreeMap;

use super::setting_key::SettingKey;

/// The settings as saved, each one only when it is.
pub type SavedSettings = BTreeMap<SettingKey, String>;
