/// How the office goes on after its connection to Discord ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionEnd {
    /// The same session can be taken up again.
    Resume,
    /// Only a new session helps.
    StartAnew,
    /// Trying again would end the same way.
    GiveUp(String),
}

impl ConnectionEnd {
    pub fn of_close_code(code: Option<u16>) -> Self {
        match code {
            Some(1000 | 1001 | 4007 | 4009) => Self::StartAnew,
            Some(4004) => Self::GiveUp("Discord doesn't know the bot's token".to_owned()),
            Some(code @ 4010..=4014) => Self::GiveUp(format!("Discord closed the connection with {code}")),
            _ => Self::Resume,
        }
    }
}
