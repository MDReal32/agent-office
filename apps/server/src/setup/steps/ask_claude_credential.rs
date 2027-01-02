use crate::settings::claude_credential::ClaudeCredential;
use crate::settings::saved_settings::SavedSettings;
use crate::settings::setting_key::SettingKey;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_error::SetupError;

const CREDENTIALS: [ClaudeCredential; 2] = [ClaudeCredential::Login, ClaudeCredential::Token];

const CREDENTIAL_LABELS: [&str; 2] = ["This machine's Claude Code login", "A token from `claude setup-token`"];

/// Asks how the owner's agents sign in to Claude. It pays for the owner's own work only. Answers the
/// token when they sign in with one.
pub fn ask_claude_credential(
    prompter: &mut impl Prompter,
    saved: &SavedSettings,
) -> Result<(ClaudeCredential, Option<String>), SetupError> {
    let saved_credential = saved
        .get(&SettingKey::ClaudeCredential)
        .and_then(|credential| ClaudeCredential::parse(credential))
        .unwrap_or(ClaudeCredential::Login);
    let initial = CREDENTIALS
        .iter()
        .position(|credential| *credential == saved_credential)
        .unwrap_or_default();
    let picked = prompter.choose(
        Question {
            title: "Claude sign-in",
            hint: "How your agents sign in to Claude. It pays for your own work only.",
        },
        &CREDENTIAL_LABELS,
        initial,
    )?;
    let credential = CREDENTIALS[picked];
    if credential == ClaudeCredential::Login {
        return Ok((credential, None));
    }

    let token = prompter.ask_secret(
        Question {
            title: "Claude token",
            hint: "What `claude setup-token` printed.",
        },
        saved.get(&SettingKey::ClaudeToken).map(String::as_str),
        "The token is needed.",
    )?;

    Ok((credential, Some(token)))
}
