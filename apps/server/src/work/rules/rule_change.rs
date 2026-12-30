/// The files to write, by their path, and what they do for the project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RuleChange {
    pub files: Vec<(String, String)>,
    pub scoped: usize,
    pub moved: usize,
}
