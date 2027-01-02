use crate::claude::effort_level::EffortLevel;

/// What a workspace itself says of its coordinator, each part None where it says nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OwnCoordinator {
    pub model: Option<String>,
    pub backup_model: Option<String>,
    pub effort: Option<EffortLevel>,
    pub instructions: Option<String>,
}
