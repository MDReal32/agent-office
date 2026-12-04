/// How the agents sign in to Claude: with the login of the person who runs the office, or with a token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClaudeCredential {
    Login,
    Token,
}

impl ClaudeCredential {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "login" => Some(ClaudeCredential::Login),
            "token" => Some(ClaudeCredential::Token),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            ClaudeCredential::Login => "login",
            ClaudeCredential::Token => "token",
        }
    }
}
