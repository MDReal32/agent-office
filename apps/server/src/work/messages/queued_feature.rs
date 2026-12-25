/// A feature the office just took on, with what the owner should know about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedFeature {
    pub id: i64,
    pub facts: String,
}
