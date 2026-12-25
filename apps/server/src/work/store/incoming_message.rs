/// A message of the owner's the office hasn't acted on yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingMessage {
    pub id: i64,
    pub text: String,
}
