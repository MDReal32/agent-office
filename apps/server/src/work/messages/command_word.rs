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
