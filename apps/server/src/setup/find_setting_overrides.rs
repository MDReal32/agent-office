use crate::settings::environment::Environment;
use crate::settings::setting_key::SettingKey;

/// The environment's variables that override a saved setting.
pub fn find_setting_overrides(environment: &Environment) -> Vec<&'static str> {
    SettingKey::ALL
        .into_iter()
        .filter_map(SettingKey::override_variable)
        .filter(|variable| environment.get(*variable).is_some_and(|value| !value.is_empty()))
        .collect()
}
