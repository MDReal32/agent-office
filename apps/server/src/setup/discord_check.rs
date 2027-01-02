/// Whether Discord knows both bots and has them in the owner's server, or what to do about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiscordCheck {
    Accepted,
    Refused(String),
}
