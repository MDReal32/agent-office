use std::path::PathBuf;

use serde_json::Value;

use crate::work::flow::step_agent::StepAgent;

/// One question for an agent that may only read.
#[derive(Debug, Clone)]
pub struct ReadingTask {
    pub agent: StepAgent,
    pub folder: PathBuf,
    pub allowed: &'static [&'static str],
    pub instructions: String,
    pub schema: Value,
    pub prompt: String,
}
