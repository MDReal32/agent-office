/// The remote a project is cloned from: what git calls it there, and its address without a name or
/// password in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectRemote {
    pub name: String,
    pub url: String,
}
