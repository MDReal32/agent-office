use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::platform_task::PlatformTask;
use super::task_kind::TaskKind;
use super::task_phase::TaskPhase;
use super::task_state::TaskState;

/// One task of a project's queue, with all a step needs to go on after the office was stopped.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkTask {
    pub id: i64,
    pub feature_id: i64,
    pub project: String,
    pub kind: TaskKind,
    pub phase: TaskPhase,
    pub state: TaskState,
    pub title: String,
    pub description: String,
    pub acceptance: Vec<String>,
    pub depends_on: Vec<i64>,
    /// The agent of the project's repository its coordinator gave the task to.
    #[serde(default)]
    pub agent: Option<String>,
    /// Whether the tester found it, so it goes before new tasks.
    pub is_bug: bool,
    /// Whether the colleagues found it missing while they talked.
    #[serde(default)]
    pub is_gap: bool,
    pub priority: i64,
    /// How often in a row it failed.
    pub failures: u32,
    /// Whether it had its one try with a fresh agent after three failures.
    pub had_last_try: bool,
    /// How often in a row the office couldn't do its own part, such as pushing while offline.
    pub office_failures: u32,
    /// How often the tester sent the feature back.
    pub test_rounds: u32,
    pub branch: Option<String>,
    /// The commit under review or test.
    pub commit: Option<String>,
    /// The folder and the last session of the step under way or interrupted. No run goes on with an
    /// earlier one's session: it starts from what was handed over.
    pub clone: Option<PathBuf>,
    pub session_id: Option<String>,
    /// How often in a row its step was handed on because a run's time was up.
    #[serde(default)]
    pub long_runs: u32,
    /// What its builder couldn't run or check, for the reviewer.
    #[serde(default)]
    pub unchecked: Vec<String>,
    /// What the last review, check or failure said to put right.
    pub feedback: Vec<String>,
    /// What the agent answered, until the office has done its own part with it.
    pub report: Option<Value>,
    /// When the commit under test was handed to alpha.
    pub deployed_at: Option<i64>,
    /// Not before this time, in seconds since 1970.
    pub waits_until: Option<i64>,
    /// The question whose answer it can't go on without.
    pub waits_for_question: Option<i64>,
    pub platform_task: Option<PlatformTask>,
    pub pull_request_url: Option<String>,
    /// Why it is parked.
    pub reason: Option<String>,
}

impl WorkTask {
    pub fn new(feature_id: i64, project: &str, kind: TaskKind, title: impl Into<String>) -> Self {
        Self {
            id: 0,
            feature_id,
            project: project.to_owned(),
            kind,
            phase: TaskPhase::first_of(kind),
            state: TaskState::Waiting,
            title: title.into(),
            description: String::new(),
            acceptance: Vec::new(),
            depends_on: Vec::new(),
            agent: None,
            is_bug: false,
            is_gap: false,
            priority: 0,
            failures: 0,
            had_last_try: false,
            office_failures: 0,
            test_rounds: 0,
            branch: None,
            commit: None,
            clone: None,
            session_id: None,
            long_runs: 0,
            unchecked: Vec::new(),
            feedback: Vec::new(),
            report: None,
            deployed_at: None,
            waits_until: None,
            waits_for_question: None,
            platform_task: None,
            pull_request_url: None,
            reason: None,
        }
    }

    /// Whether an agent was given any of its steps, the first of which names its branch.
    pub fn is_begun(&self) -> bool {
        self.state == TaskState::Interrupted || self.branch.is_some()
    }

    /// Goes on with another step, which starts with a session and a folder of its own.
    pub fn enter(&mut self, phase: TaskPhase) {
        self.phase = phase;
        self.state = TaskState::Waiting;
        self.clone = None;
        self.session_id = None;
        self.long_runs = 0;
        self.report = None;
        self.waits_until = None;
        self.waits_for_question = None;
        self.office_failures = 0;
    }

    /// Tests again from the integration branch's head, with every try left.
    pub fn start_testing_anew(&mut self) {
        self.enter(TaskPhase::TestLocally);
        self.commit = None;
        self.deployed_at = None;
        self.failures = 0;
        self.had_last_try = false;
        self.feedback.clear();
    }
}
