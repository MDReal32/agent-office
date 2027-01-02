/// Something in the server the clean left as it was, because Discord didn't take the change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanRefusal {
    pub name: String,
    /// What Discord answered.
    pub reason: String,
}
