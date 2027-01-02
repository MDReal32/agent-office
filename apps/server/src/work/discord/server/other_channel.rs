/// A channel another office left in the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OtherChannel {
    pub id: String,
    /// Its topic without the other office's mark, when it had that mark.
    pub unmarked_topic: Option<String>,
}
