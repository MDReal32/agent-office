use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscordAuthor {
    pub id: String,
    #[serde(default)]
    pub bot: bool,
}
