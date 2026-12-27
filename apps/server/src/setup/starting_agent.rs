/// An agent the office ships: the file it comes from, and the id it gets in the workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartingAgent {
    pub template: &'static str,
    pub id: String,
}
