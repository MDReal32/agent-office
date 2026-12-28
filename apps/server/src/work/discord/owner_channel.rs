/// A channel in Discord to write to the owner in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnerChannel {
    pub id: String,
    /// Whether it is the owner's direct messages with the bot.
    pub is_direct: bool,
}
