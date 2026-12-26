use serde::{Deserialize, Serialize};

use crate::work::tasks::task_phase::TaskPhase;

/// Who speaks in a feature's thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Speaker {
    Coordinator,
    Builder,
    Reviewer,
    Tester,
    Owner,
}

impl Speaker {
    /// Everybody who answers when they are asked: the owner only reads along.
    pub const COLLEAGUES: [Self; 4] = [Self::Coordinator, Self::Builder, Self::Reviewer, Self::Tester];

    pub fn of(phase: TaskPhase) -> Self {
        match phase {
            TaskPhase::Learn | TaskPhase::Plan => Self::Coordinator,
            TaskPhase::Build | TaskPhase::Fix => Self::Builder,
            TaskPhase::Review => Self::Reviewer,
            TaskPhase::TestLocally | TaskPhase::TestAlpha | TaskPhase::TestMobile => Self::Tester,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Coordinator => "coordinator",
            Self::Builder => "builder",
            Self::Reviewer => "reviewer",
            Self::Tester => "tester",
            Self::Owner => "owner",
        }
    }
}
