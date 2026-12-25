/// Which of a clone's files an agent may change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WriteScope {
    Nothing,
    AllBut(Vec<String>),
    Only(Vec<String>),
}
