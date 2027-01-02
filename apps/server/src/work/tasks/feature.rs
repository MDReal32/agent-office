use serde::{Deserialize, Serialize};

use super::decision::Decision;
use super::feature_state::FeatureState;
use super::platform_task::PlatformTask;
use super::test_record::TestRecord;

/// One line of the owner's, and what became of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Feature {
    pub id: i64,
    pub project: String,
    /// The owner's own words.
    pub request: String,
    pub title: String,
    pub plan_line: String,
    /// What the feature does for the people who use it, which is all the tester is told.
    pub description: String,
    pub state: FeatureState,
    pub priority: i64,
    pub decisions: Vec<Decision>,
    pub red_flags: Vec<String>,
    pub risks: Vec<String>,
    /// What nobody has checked yet of the merged work, for the tester.
    #[serde(default)]
    pub unchecked: Vec<String>,
    pub tests: Vec<TestRecord>,
    /// The commit that passed the last test.
    pub passed_commit: Option<String>,
    pub reason: Option<String>,
    /// The ticket of an idea the owner approved, which covers all its tasks.
    #[serde(default)]
    pub ticket: Option<PlatformTask>,
}

impl Feature {
    pub fn new(project: &str, request: &str) -> Self {
        Self {
            id: 0,
            project: project.to_owned(),
            request: request.to_owned(),
            title: request.to_owned(),
            plan_line: String::new(),
            description: String::new(),
            state: FeatureState::Queued,
            priority: 0,
            decisions: Vec::new(),
            red_flags: Vec::new(),
            risks: Vec::new(),
            unchecked: Vec::new(),
            tests: Vec::new(),
            passed_commit: None,
            reason: None,
            ticket: None,
        }
    }
}
