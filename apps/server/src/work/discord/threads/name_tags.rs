use crate::work::discord::discord_message::DiscordMessage;
use crate::work::discord::server::server_places::ServerPlaces;
use crate::work::talk::speaker::Speaker;

/// A message with names in the place of Discord's ids, and the first colleague it tags. The bots stand
/// for the coordinator.
pub fn name_tags(message: &DiscordMessage, places: &ServerPlaces) -> (String, Option<Speaker>) {
    let bots = message
        .mentions
        .iter()
        .filter(|mentioned| mentioned.bot)
        .map(|bot| (format!("<@{}>", bot.id), Speaker::Coordinator));
    let roles = Speaker::COLLEAGUES.into_iter().filter_map(|speaker| {
        let role = places.roles.get(speaker.name())?;

        Some((format!("<@&{role}>"), speaker))
    });
    let mut text = message.content.clone();
    let mut first: Option<(usize, Speaker)> = None;
    for (tag, speaker) in bots.chain(roles) {
        let Some(place) = message.content.find(&tag) else {
            continue;
        };
        if first.is_none_or(|(earlier, _)| place < earlier) {
            first = Some((place, speaker));
        }
        text = text.replace(&tag, &format!("@{}", speaker.name()));
    }

    (text, first.map(|(_, speaker)| speaker))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::name_tags;
    use crate::work::discord::server::server_places::ServerPlaces;
    use crate::work::talk::speaker::Speaker;

    #[test]
    fn names_everybody_tagged_and_turns_to_the_first() {
        let places = ServerPlaces {
            roles: [
                ("builder".to_owned(), "81".to_owned()),
                ("reviewer".to_owned(), "82".to_owned()),
            ]
            .into(),
            ..ServerPlaces::default()
        };
        let message = serde_json::from_value(json!({
            "id": "1",
            "channel_id": "2",
            "author": { "id": "42" },
            "content": "<@&82> and <@&81>, listen to <@101>, not to <@43>",
            "mentions": [{ "id": "101", "bot": true }, { "id": "43" }]
        }))
        .unwrap();

        let (text, to) = name_tags(&message, &places);

        assert_eq!(text, "@reviewer and @builder, listen to @coordinator, not to <@43>");
        assert_eq!(to, Some(Speaker::Reviewer));
    }
}
