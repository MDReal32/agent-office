use url::Url;

use crate::github::constants::GITHUB_CALLBACK_PATH;
use crate::github::entrance::Entrance;
use crate::settings::saved_settings::SavedSettings;
use crate::settings::setting_key::SettingKey;
use crate::setup::check_github_app::check_github_app;
use crate::setup::github_check::GithubCheck;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_context::SetupContext;
use crate::setup::setup_error::SetupError;
use crate::setup::tone::Tone;

/// Asks for the GitHub App's client ID and secret until GitHub accepts them, and answers both.
pub async fn ask_github_app(
    prompter: &mut impl Prompter,
    context: &SetupContext,
    office_url: &str,
    github_host: &str,
    entrance: &Entrance,
    saved: &SavedSettings,
) -> Result<(String, String), SetupError> {
    let callback_url = Url::parse(office_url)
        .and_then(|url| url.join(GITHUB_CALLBACK_PATH))
        .map_or_else(|_| format!("{office_url}{GITHUB_CALLBACK_PATH}"), String::from);
    let mut lines = vec![
        format!("The office signs people in with a GitHub App on {github_host}. In the App's settings:"),
        format!("Callback URL  {callback_url}"),
    ];
    match entrance {
        Entrance::Members(org) => lines.extend([
            "Permission    Organization, \"Members\", read-only".to_owned(),
            format!("Installed on  {org}"),
        ]),
        Entrance::Owner(_) => lines.push("Permission    none".to_owned()),
    }
    prompter.note("GitHub App", &lines)?;

    let access_token_url = (context.find_github)(github_host).access_token_url;
    let mut client_id = saved.get(&SettingKey::GithubClientId).cloned().unwrap_or_default();
    loop {
        client_id = prompter.ask(
            Question {
                title: "Client ID",
                hint: "From the App's settings, not its App ID.",
            },
            &client_id,
            |answer| match answer {
                "" => Err("The client ID is needed.".to_owned()),
                answer => Ok(answer.to_owned()),
            },
        )?;
        let client_secret = prompter.ask_secret(
            Question {
                title: "Client secret",
                hint: "Generated in the App's settings, where GitHub shows it once.",
            },
            saved.get(&SettingKey::GithubClientSecret).map(String::as_str),
            "The client secret is needed.",
        )?;

        let checked = prompter
            .wait(
                &format!("Checking them with {github_host}"),
                check_github_app(&access_token_url, &client_id, &client_secret),
            )
            .await?
            .map_err(|reason| SetupError::GithubCheck {
                host: github_host.to_owned(),
                reason,
            })?;
        if checked == GithubCheck::Accepted {
            prompter.say(Tone::Success, "GitHub accepts them.")?;
            return Ok((client_id, client_secret));
        }
        prompter.say(
            Tone::Warning,
            "GitHub refused this client ID and secret. Check them and try again.",
        )?;
    }
}
