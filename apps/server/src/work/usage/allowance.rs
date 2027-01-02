use serde::Serialize;

/// What the plan's usage lets the office do now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Allowance {
    Normal,
    /// Work goes on with few agents side by side.
    FewAgents,
    /// Tasks that were begun go on, with few agents side by side, and no other is.
    NoNewJobs,
    /// Running agents may finish, and nothing starts.
    NoNewTasks,
    /// Running agents save and stop.
    Pause,
    /// The usage isn't known, so nothing starts until it is.
    Unknown,
}

impl Allowance {
    /// Whether anything may start, be it only the next step of a task that was begun.
    pub fn may_start(self) -> bool {
        matches!(self, Self::Normal | Self::FewAgents | Self::NoNewJobs)
    }

    /// Whether the office may begin something it hasn't begun yet.
    pub fn may_take_new_jobs(self) -> bool {
        matches!(self, Self::Normal | Self::FewAgents)
    }

    /// Whether the plan is known to be too full for any work to start.
    pub fn is_limited(self) -> bool {
        matches!(self, Self::NoNewTasks | Self::Pause)
    }
}
