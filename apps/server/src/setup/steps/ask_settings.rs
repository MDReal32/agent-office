use super::ask_claude_credential::ask_claude_credential;
use super::ask_discord::ask_discord;
use super::ask_github_app::ask_github_app;
use super::ask_github_host::ask_github_host;
use super::ask_github_org::ask_github_org;
use super::ask_office_name::ask_office_name;
use super::ask_office_url::ask_office_url;
use super::find_office_owner::find_office_owner;
use crate::github::entrance::Entrance;
use crate::settings::environment::Environment;
use crate::settings::resolve_office_settings::resolve_office_settings;
use crate::settings::saved_settings::SavedSettings;
use crate::settings::setting_key::SettingKey;
use crate::setup::located_workspace::LocatedWorkspace;
use crate::setup::prompter::Prompter;
use crate::setup::setup_answers::SetupAnswers;
use crate::setup::setup_context::SetupContext;
use crate::setup::setup_error::SetupError;

/// Asks for every setting, with the saved answer filled in, and checks them together.
pub async fn ask_settings(
    prompter: &mut impl Prompter,
    context: &SetupContext,
    saved: &SavedSettings,
    located: &LocatedWorkspace,
) -> Result<SetupAnswers, SetupError> {
    let office_name = match &located.office {
        Some(office) => Some(ask_office_name(prompter, office.name.as_deref())?),
        None => None,
    };
    let office_url = ask_office_url(prompter, saved)?;
    let github_host = ask_github_host(prompter, saved)?;
    let github_org = match &located.office {
        Some(_) => None,
        None => Some(ask_github_org(prompter, located.github_org.as_deref())?),
    };
    let (client_id, client_secret) = ask_github_app(
        prompter,
        context,
        &office_url,
        &github_host,
        github_org.as_deref(),
        saved,
    )
    .await?;
    let entrance = match github_org {
        Some(org) => Entrance::Members(org),
        None => {
            let known = located.office.as_ref().and_then(|office| office.owner.as_deref());
            let github = (context.find_github)(&github_host);
            let app = (client_id.as_str(), client_secret.as_str());
            find_office_owner(prompter, context, &office_url, github, app, known)
                .await
                .map(Entrance::Owner)?
        }
    };
    let (claude_credential, claude_token) = ask_claude_credential(prompter, saved)?;

    let discord = ask_discord(prompter, context, saved).await?;

    let mut settings = SavedSettings::from([
        (SettingKey::OfficeUrl, office_url),
        (SettingKey::GithubHost, github_host),
        (SettingKey::GithubClientId, client_id),
        (SettingKey::GithubClientSecret, client_secret),
        (SettingKey::ClaudeCredential, claude_credential.as_str().to_owned()),
    ]);
    if let Some(token) = claude_token {
        settings.insert(SettingKey::ClaudeToken, token);
    }
    settings.extend(discord);
    resolve_office_settings(&settings, &Environment::new())?;

    Ok(SetupAnswers {
        settings,
        office_name,
        entrance,
    })
}
