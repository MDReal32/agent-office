/// What a pause, a resume or a place in the queue is for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkTarget {
    Office,
    Project(String),
    Feature(i64),
}

impl WorkTarget {
    /// A feature's number says more than its project's name.
    pub fn of(project: Option<String>, id: Option<i64>) -> Self {
        match (id, project) {
            (Some(id), _) => Self::Feature(id),
            (None, Some(project)) => Self::Project(project),
            (None, None) => Self::Office,
        }
    }
}
