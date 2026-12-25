use crate::settings::check_discord_id::check_discord_id;
use crate::settings::discord_settings::DiscordSettings;
use crate::settings::saved_settings::SavedSettings;
use crate::settings::setting_key::SettingKey;
use crate::setup::check_discord::check_discord;
use crate::setup::discord_check::DiscordCheck;
use crate::setup::prompter::Prompter;
use crate::setup::question::Question;
use crate::setup::setup_context::SetupContext;
use crate::setup::setup_error::SetupError;
use crate::setup::tone::Tone;

const CHOICES: [&str; 2] = ["Without Discord", "With two bots in my Discord server"];

/// Asks whether the owner wants to talk with the office over Discord, and for the two bots until
/// Discord accepts them. Answers the settings to save, none without Discord.
pub async fn ask_discord(
    prompter: &mut impl Prompter,
    context: &SetupContext,
    saved: &SavedSettings,
) -> Result<SavedSettings, SetupError> {
    let picked = prompter.choose(
        Question {
            title: "Discord",
            hint: "Where the coordinator talks with you when you aren't in the office.",
        },
        &CHOICES,
        usize::from(saved.contains_key(&SettingKey::DiscordOwnerId)),
    )?;
    if picked == 0 {
        return Ok(SavedSettings::new());
    }
    prompter.note(
        "Discord bots",
        &[
            "Make two applications at discord.com/developers, each with a bot:".to_owned(),
            "Coordinator   writes with you, and only with you".to_owned(),
            "Manager       makes the channels and roles, and says nothing".to_owned(),
            "Their tokens are saved in the office's own database, never in a .env.".to_owned(),
        ],
    )?;

    let mut settings = saved.clone();
    loop {
        let discord = ask_once(prompter, &settings)?;
        settings = SavedSettings::from([
            (SettingKey::DiscordOwnerId, discord.owner_id.clone()),
            (SettingKey::DiscordServerId, discord.server_id.clone()),
            (SettingKey::DiscordCoordinatorToken, discord.coordinator_token.clone()),
            (SettingKey::DiscordManagerToken, discord.manager_token.clone()),
        ]);
        let checked = prompter
            .wait(
                "Checking them with Discord",
                check_discord(&context.discord_api, &discord),
            )
            .await?
            .map_err(|reason| SetupError::DiscordCheck { reason })?;
        match checked {
            DiscordCheck::Accepted => {
                prompter.say(Tone::Success, "Discord accepts them, and both are in your server.")?;
                return Ok(settings);
            }
            DiscordCheck::Refused(problem) => prompter.say(Tone::Warning, &problem)?,
        }
    }
}

fn ask_once(prompter: &mut impl Prompter, saved: &SavedSettings) -> Result<DiscordSettings, SetupError> {
    let known = |key: SettingKey| saved.get(&key).map(String::as_str);
    let check = |answer: &str| check_discord_id(answer).map_err(str::to_owned);

    Ok(DiscordSettings {
        owner_id: prompter.ask(
            Question {
                title: "Your Discord user ID",
                hint: "The only person the coordinator listens to.",
            },
            known(SettingKey::DiscordOwnerId).unwrap_or_default(),
            check,
        )?,
        server_id: prompter.ask(
            Question {
                title: "Server ID",
                hint: "The server the two bots are in.",
            },
            known(SettingKey::DiscordServerId).unwrap_or_default(),
            check,
        )?,
        coordinator_token: prompter.ask_secret(
            Question {
                title: "Coordinator's token",
                hint: "From the application's Bot page, where Discord shows it once.",
            },
            known(SettingKey::DiscordCoordinatorToken),
            "The coordinator's token is needed.",
        )?,
        manager_token: prompter.ask_secret(
            Question {
                title: "Manager's token",
                hint: "From the other application's Bot page.",
            },
            known(SettingKey::DiscordManagerToken),
            "The manager's token is needed.",
        )?,
    })
}
