use serde::{Deserialize, Serialize};

use super::task_kind::TaskKind;

/// Which step of its task comes next, or runs now. One agent does one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TaskPhase {
    Learn,
    Plan,
    Build,
    Review,
    Fix,
    TestLocally,
    TestAlpha,
    TestMobile,
}

impl TaskPhase {
    pub fn first_of(kind: TaskKind) -> Self {
        match kind {
            TaskKind::Plan => Self::Learn,
            TaskKind::Build => Self::Build,
            TaskKind::Test => Self::TestLocally,
        }
    }

    /// How near the task is to its end, the nearest first.
    pub fn steps_left(self) -> u8 {
        match self {
            Self::TestMobile => 0,
            Self::TestAlpha => 1,
            Self::TestLocally => 2,
            Self::Review => 3,
            Self::Fix => 4,
            Self::Build => 5,
            Self::Plan => 6,
            Self::Learn => 7,
        }
    }

    pub fn is_test(self) -> bool {
        matches!(self, Self::TestLocally | Self::TestAlpha | Self::TestMobile)
    }

    pub fn is_building(self) -> bool {
        matches!(self, Self::Build | Self::Fix)
    }

    /// Whether the step's brief lists the pages of the code: the steps that read and change the code do.
    pub fn reads_code_pages(self) -> bool {
        matches!(self, Self::Plan | Self::Build | Self::Fix | Self::Review)
    }

    pub fn describe(self) -> &'static str {
        match self {
            Self::Learn => "learning the project",
            Self::Plan => "planning",
            Self::Build => "building",
            Self::Review => "in review",
            Self::Fix => "fixing",
            Self::TestLocally => "testing locally",
            Self::TestAlpha => "testing on alpha",
            Self::TestMobile => "testing the mobile app",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TaskPhase;

    #[test]
    fn lists_the_pages_of_the_code_for_plan_build_fix_and_review_steps_only() {
        for phase in [TaskPhase::Plan, TaskPhase::Build, TaskPhase::Fix, TaskPhase::Review] {
            assert!(phase.reads_code_pages(), "{phase:?}");
        }
        for phase in [
            TaskPhase::Learn,
            TaskPhase::TestLocally,
            TaskPhase::TestAlpha,
            TaskPhase::TestMobile,
        ] {
            assert!(!phase.reads_code_pages(), "{phase:?}");
        }
    }
}
