use super::check_discord_id::check_discord_id;
use super::discord_settings::DiscordSettings;
use super::saved_settings::SavedSettings;
use super::setting_key::SettingKey;

/// What the office needs for Discord, or None when it doesn't use it. Answers every setting that is
/// missing or wrong, since one alone is of no use.
pub fn read_discord_settings(
    settings: &SavedSettings,
) -> Result<Option<DiscordSettings>, Vec<(SettingKey, &'static str)>> {
    if !SettingKey::DISCORD.iter().any(|key| settings.contains_key(key)) {
        return Ok(None);
    }
    let mut issues = Vec::new();
    let [owner_id, server_id] = [SettingKey::DiscordOwnerId, SettingKey::DiscordServerId].map(|key| {
        check_discord_id(settings.get(&key).map_or("", String::as_str)).unwrap_or_else(|message| {
            issues.push((key, message));
            String::new()
        })
    });
    let [coordinator_token, manager_token] = [SettingKey::DiscordCoordinatorToken, SettingKey::DiscordManagerToken]
        .map(|key| {
            let token = settings.get(&key).cloned().unwrap_or_default();
            if token.is_empty() {
                issues.push((key, "the office uses Discord, but this bot's token isn't saved"));
            }
            token
        });
    if !issues.is_empty() {
        return Err(issues);
    }

    Ok(Some(DiscordSettings {
        owner_id,
        server_id,
        coordinator_token,
        manager_token,
    }))
}

#[cfg(test)]
mod tests {
    use super::read_discord_settings;
    use crate::settings::saved_settings::SavedSettings;
    use crate::settings::setting_key::SettingKey;

    #[test]
    fn takes_all_of_it_or_nothing() {
        let mut settings = SavedSettings::new();
        assert_eq!(read_discord_settings(&settings), Ok(None));

        settings.insert(SettingKey::DiscordOwnerId, "42".to_owned());
        settings.insert(SettingKey::DiscordServerId, "a server".to_owned());
        settings.insert(SettingKey::DiscordManagerToken, "manager".to_owned());
        let wrong: Vec<SettingKey> = read_discord_settings(&settings)
            .unwrap_err()
            .into_iter()
            .map(|(key, _)| key)
            .collect();
        assert_eq!(
            wrong,
            [SettingKey::DiscordServerId, SettingKey::DiscordCoordinatorToken]
        );

        settings.insert(SettingKey::DiscordServerId, "7".to_owned());
        settings.insert(SettingKey::DiscordCoordinatorToken, "coordinator".to_owned());
        let discord = read_discord_settings(&settings).unwrap().unwrap();
        assert_eq!((discord.owner_id.as_str(), discord.server_id.as_str()), ("42", "7"));
    }
}
