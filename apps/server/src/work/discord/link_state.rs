/// What [`super::discord_link::DiscordLink`] keeps.
#[derive(Debug, Default)]
pub struct LinkState {
    pub is_connected: bool,
    pub since: i64,
    pub lost_at: Option<i64>,
}
