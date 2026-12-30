use super::constants::{CLAUDE_TOKEN_VARIABLE, OFFICE_SESSION_MARKER, REQUEST_LIMITS};
use super::is_passed_to_agents::is_passed_to_agents;
use crate::settings::claude_credential::ClaudeCredential;
use crate::settings::environment::Environment;
use crate::settings::office_settings::OfficeSettings;

/// What the agents' Claude Code sees of the environment, with the Claude credential setup chose,
/// never one left in the environment, the limits that keep a request small, and the office's marker.
pub fn build_agent_environment(environment: &Environment, settings: &OfficeSettings) -> Environment {
    let mut passed: Environment = environment
        .iter()
        .filter(|(name, _)| is_passed_to_agents(name) && name.as_str() != CLAUDE_TOKEN_VARIABLE)
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    if settings.claude_credential == ClaudeCredential::Token
        && let Some(token) = &settings.claude_token
    {
        passed.insert(CLAUDE_TOKEN_VARIABLE.to_owned(), token.clone());
    }
    for (name, value) in REQUEST_LIMITS {
        passed.entry(name.to_owned()).or_insert_with(|| value.to_owned());
    }
    passed.insert(OFFICE_SESSION_MARKER.0.to_owned(), OFFICE_SESSION_MARKER.1.to_owned());

    passed
}

#[cfg(test)]
mod tests {
    use super::build_agent_environment;
    use crate::settings::claude_credential::ClaudeCredential;
    use crate::settings::environment::Environment;
    use crate::settings::office_settings::OfficeSettings;

    fn settings(claude_credential: ClaudeCredential) -> OfficeSettings {
        OfficeSettings {
            office_url: "http://localhost:3500".to_owned(),
            network_urls: Vec::new(),
            github_host: "github.com".to_owned(),
            github_client_id: None,
            github_client_secret: None,
            claude_credential,
            claude_token: Some("office-token".to_owned()),
            discord: None,
        }
    }

    fn environment() -> Environment {
        Environment::from([
            ("PATH".to_owned(), "/bin".to_owned()),
            ("Path".to_owned(), "C:\\bin".to_owned()),
            ("CLAUDE_CONFIG_DIR".to_owned(), "/claude".to_owned()),
            ("CLAUDE_CODE_OAUTH_TOKEN".to_owned(), "left-token".to_owned()),
            ("GITHUB_APP_CLIENT_SECRET".to_owned(), "secret".to_owned()),
            ("CLAUDE_CODE_AUTO_COMPACT_WINDOW".to_owned(), "200000".to_owned()),
        ])
    }

    #[test]
    fn passes_only_the_system_and_claude_variables_with_the_offices_own() {
        let passed = build_agent_environment(&environment(), &settings(ClaudeCredential::Login));

        assert_eq!(
            passed,
            Environment::from([
                ("PATH".to_owned(), "/bin".to_owned()),
                ("Path".to_owned(), "C:\\bin".to_owned()),
                ("CLAUDE_CONFIG_DIR".to_owned(), "/claude".to_owned()),
                ("CLAUDE_CODE_AUTO_COMPACT_WINDOW".to_owned(), "200000".to_owned()),
                ("CLAUDE_CODE_DISABLE_BUNDLED_SKILLS".to_owned(), "1".to_owned()),
                ("CLAUDE_CODE_DISABLE_GIT_INSTRUCTIONS".to_owned(), "1".to_owned()),
                ("AGENT_OFFICE_SESSION".to_owned(), "1".to_owned()),
            ])
        );
    }

    #[test]
    fn signs_in_with_the_token_setup_saved_never_one_left_in_the_environment() {
        let passed = build_agent_environment(&environment(), &settings(ClaudeCredential::Token));

        assert_eq!(passed["CLAUDE_CODE_OAUTH_TOKEN"], "office-token");
    }
}
