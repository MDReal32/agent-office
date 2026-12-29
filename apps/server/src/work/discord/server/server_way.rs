use super::office_mark::OfficeMark;

/// What the bot does about the owner's server, as the server and the owner's answer about it tell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerWay {
    /// The server is this office's, or free, and the bot starts.
    Open,
    /// The bot keeps off the server until the owner answers.
    HeldBack,
    /// The owner said to take the server over from this office.
    TakeOver(OfficeMark),
}
