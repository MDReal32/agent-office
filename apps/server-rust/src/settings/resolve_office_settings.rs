use url::Url;

use super::apply_setting_overrides::apply_setting_overrides;
use super::claude_credential::ClaudeCredential;
use super::constants::{DEFAULT_GITHUB_HOST, DEFAULT_OFFICE_URL};
use super::environment::Environment;
use super::is_bare_host::is_bare_host;
use super::office_settings::OfficeSettings;
use super::saved_settings::SavedSettings;
use super::setting_key::SettingKey;
use super::settings_error::SettingsError;
use crate::access::is_loopback_hostname::is_loopback_hostname;

/// The saved settings with the environment's overrides, checked and with the defaults filled in. It
/// names every wrong setting, not only the first.
pub fn resolve_office_settings(
    saved: &SavedSettings,
    environment: &Environment,
) -> Result<OfficeSettings, SettingsError> {
    let settings = apply_setting_overrides(saved, environment);
    let value = |key: SettingKey| settings.get(&key).map(String::as_str);
    let mut issues = Vec::new();
    let mut refuse = |key: SettingKey, message: &str| issues.push(format!("✖ {message}\n  → at {}", key.field()));

    let office_url = value(SettingKey::OfficeUrl).unwrap_or(DEFAULT_OFFICE_URL).to_owned();
    match Url::parse(&office_url) {
        Err(_) => refuse(SettingKey::OfficeUrl, "Invalid URL"),
        Ok(url) if !url.host_str().is_some_and(is_loopback_hostname) => refuse(
            SettingKey::OfficeUrl,
            "the office runs agents on this machine, so it may only listen on a loopback address",
        ),
        Ok(_) => {}
    }

    let github_host = value(SettingKey::GithubHost)
        .unwrap_or(DEFAULT_GITHUB_HOST)
        .trim()
        .to_lowercase();
    if !is_bare_host(&github_host) {
        refuse(
            SettingKey::GithubHost,
            "give the host alone, such as github.com or github.example.com, without https:// or a path",
        );
    }

    let mut filled = |key: SettingKey| {
        let found = value(key).map(str::to_owned);
        if found.as_deref() == Some("") {
            refuse(key, "must not be empty");
        }
        found
    };
    let github_client_id = filled(SettingKey::GithubClientId);
    let github_client_secret = filled(SettingKey::GithubClientSecret);
    let claude_token = filled(SettingKey::ClaudeToken);

    let claude_credential = match value(SettingKey::ClaudeCredential) {
        None => ClaudeCredential::Login,
        Some(credential) => ClaudeCredential::parse(credential).unwrap_or_else(|| {
            refuse(
                SettingKey::ClaudeCredential,
                "Invalid option: expected one of \"login\"|\"token\"",
            );
            ClaudeCredential::Login
        }),
    };
    if claude_credential == ClaudeCredential::Token && claude_token.as_deref().is_none_or(str::is_empty) {
        refuse(
            SettingKey::ClaudeToken,
            "the agents sign in to Claude with a token, but no token is saved",
        );
    }

    if !issues.is_empty() {
        return Err(SettingsError::Invalid(issues.join("\n")));
    }

    Ok(OfficeSettings {
        office_url,
        github_host,
        github_client_id,
        github_client_secret,
        claude_credential,
        claude_token,
    })
}

#[cfg(test)]
mod tests {
    use super::resolve_office_settings;
    use crate::settings::claude_credential::ClaudeCredential;
    use crate::settings::environment::Environment;
    use crate::settings::office_settings::OfficeSettings;
    use crate::settings::saved_settings::SavedSettings;
    use crate::settings::setting_key::SettingKey;
    use crate::settings::settings_error::SettingsError;

    fn environment(pairs: &[(&str, &str)]) -> Environment {
        pairs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    fn saved(pairs: &[(SettingKey, &str)]) -> SavedSettings {
        pairs.iter().map(|(key, value)| (*key, (*value).to_owned())).collect()
    }

    #[test]
    fn defaults_the_address_the_github_host_and_the_claude_sign_in() {
        assert_eq!(
            resolve_office_settings(&SavedSettings::new(), &Environment::new()).unwrap(),
            OfficeSettings {
                office_url: "http://localhost:3500".to_owned(),
                github_host: "github.com".to_owned(),
                github_client_id: None,
                github_client_secret: None,
                claude_credential: ClaudeCredential::Login,
                claude_token: None,
            }
        );
    }

    #[test]
    fn lets_an_agent_office_variable_override_a_saved_setting_and_nothing_else() {
        let settings = resolve_office_settings(
            &saved(&[
                (SettingKey::OfficeUrl, "http://localhost:4100"),
                (SettingKey::GithubClientId, "Iv1.saved"),
            ]),
            &environment(&[
                ("AGENT_OFFICE_URL", "http://127.0.0.1:4200"),
                ("GITHUB_APP_CLIENT_ID", "Iv1.the-workspace-own"),
                ("CLAUDE_CODE_OAUTH_TOKEN", "the-shell-own"),
            ]),
        )
        .unwrap();

        assert_eq!(settings.office_url, "http://127.0.0.1:4200");
        assert_eq!(settings.github_client_id.as_deref(), Some("Iv1.saved"));
        assert_eq!(settings.claude_token, None);
    }

    #[test]
    fn signs_the_agents_in_with_a_claude_token_from_the_environment() {
        let settings = resolve_office_settings(
            &SavedSettings::new(),
            &environment(&[("AGENT_OFFICE_CLAUDE_TOKEN", "token")]),
        )
        .unwrap();

        assert_eq!(settings.claude_credential, ClaudeCredential::Token);
        assert_eq!(settings.claude_token.as_deref(), Some("token"));
    }

    #[test]
    fn refuses_an_address_off_this_machine_a_host_with_a_path_and_a_token_sign_in_without_a_token() {
        for wrong in [
            saved(&[(SettingKey::OfficeUrl, "http://example.com")]),
            saved(&[(SettingKey::GithubHost, "https://github.com/login")]),
            saved(&[(SettingKey::ClaudeCredential, "token")]),
        ] {
            let error = resolve_office_settings(&wrong, &Environment::new()).unwrap_err();
            assert!(matches!(error, SettingsError::Invalid(_)), "{wrong:?}");
        }
    }

    #[test]
    fn takes_the_ipv6_loopback_address() {
        let settings = resolve_office_settings(
            &saved(&[(SettingKey::OfficeUrl, "http://[::1]:3500")]),
            &Environment::new(),
        );

        assert!(settings.is_ok());
    }
}
