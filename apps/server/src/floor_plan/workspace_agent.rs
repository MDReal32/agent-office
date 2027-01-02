use super::person::Person;

/// An agent the workspace defines, with the department that gives it its desk and the person it is
/// played as, both None when its file names none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceAgent {
    pub id: String,
    pub department: Option<String>,
    pub person: Option<Person>,
}
