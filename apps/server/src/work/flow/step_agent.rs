use crate::claude::effort_level::EffortLevel;

/// Who does a step: whose desk it is drawn at, and how its Claude Code runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepAgent {
    pub desk: String,
    pub model: String,
    pub backup_model: Option<String>,
    pub effort: EffortLevel,
    pub instructions: Option<String>,
}
