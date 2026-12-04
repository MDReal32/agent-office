use super::claude_credential::ClaudeCredential;
use super::environment::Environment;
use super::saved_settings::SavedSettings;
use super::setting_key::SettingKey;

/// The saved settings with each one an `AGENT_OFFICE_` environment variable sets replaced by it. A
/// Claude token from the environment also makes the agents sign in with it.
pub fn apply_setting_overrides(saved: &SavedSettings, environment: &Environment) -> SavedSettings {
    let mut settings = saved.clone();
    for key in SettingKey::ALL {
        let Some(variable) = key.override_variable() else {
            continue;
        };
        if let Some(value) = environment.get(variable).filter(|value| !value.is_empty()) {
            settings.insert(key, value.clone());
        }
    }
    let token_overridden = environment
        .get("AGENT_OFFICE_CLAUDE_TOKEN")
        .is_some_and(|value| !value.is_empty());
    if token_overridden {
        settings.insert(
            SettingKey::ClaudeCredential,
            ClaudeCredential::Token.as_str().to_owned(),
        );
    }

    settings
}
