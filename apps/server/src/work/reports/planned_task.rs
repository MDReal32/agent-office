use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlannedTask {
    pub title: String,
    pub description: String,
    pub acceptance: Vec<String>,
    /// Which of the tasks before it in the plan it needs, counted from 1.
    pub depends_on: Vec<usize>,
}
