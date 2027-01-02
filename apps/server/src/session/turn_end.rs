/// How a session's turn ended: with its closing text, or with why it failed.
pub type TurnEnd = Result<String, String>;
