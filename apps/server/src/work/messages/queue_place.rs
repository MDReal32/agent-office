/// Where the owner wants a feature among the others of its project.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueuePlace {
    First,
    Usual,
    Last,
}
