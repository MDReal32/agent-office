use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DiscordAuthor {
    pub id: String,
    #[serde(default)]
    pub bot: bool,
}
