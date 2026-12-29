use super::office_mark::OfficeMark;

/// The server the bot keeps off, and what an answer about it needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldServer {
    pub server_id: String,
    /// The office that uses it, or the one the owner's last answer was about.
    pub office: OfficeMark,
    /// The address where the owner lets the bot into a new server.
    pub invitation: String,
}
