/// What a short phrase of the owner's stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandWord {
    Status,
    Details,
    Pause,
    Resume,
    Cancel,
    First,
    Usual,
    Last,
    CleanServer,
}

impl CommandWord {
    /// Whether it is never about one project or feature, so a message that names one doesn't mean it.
    pub fn is_for_office_alone(self) -> bool {
        self == Self::CleanServer
    }
}
