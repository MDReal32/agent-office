use url::form_urlencoded::byte_serialize;

/// Where Discord keeps who reacted to a message with an emoji.
pub fn reaction_path(channel_id: &str, message_id: &str, emoji: &str) -> String {
    let emoji: String = byte_serialize(emoji.as_bytes()).collect();

    format!("/channels/{channel_id}/messages/{message_id}/reactions/{emoji}")
}

#[cfg(test)]
mod tests {
    use super::reaction_path;

    #[test]
    fn names_an_emoji_by_its_bytes() {
        assert_eq!(
            reaction_path("1", "2", "👍"),
            "/channels/1/messages/2/reactions/%F0%9F%91%8D"
        );
    }
}
