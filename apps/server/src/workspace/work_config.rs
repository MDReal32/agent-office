use indexmap::IndexMap;
use serde::Deserialize;

use super::owner_chat_config::OwnerChatConfig;
use super::project_config::ProjectConfig;
use super::usage_thresholds::UsageThresholds;
use super::work_agents::WorkAgents;
use super::worktree_mode::WorktreeMode;
use crate::claude::effort_level::EffortLevel;

/// How the office works by itself, and on which projects. Without a project it does not.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct WorkConfig {
    pub usage: UsageThresholds,
    pub parallel_agents: usize,
    pub few_agents: usize,
    /// What a project does that names no `worktrees` of its own.
    pub worktrees: WorktreeMode,
    /// How long an agent told to save has before the office stops it.
    pub save_minutes: u64,
    /// How long one run of an agent may be. Then it hands over, and a new run goes on.
    pub run_minutes: u64,
    /// When the day ends and the owner hears of the release, as `HH:MM` in the company's time zone.
    pub release_time: String,
    pub owner_chat: OwnerChatConfig,
    pub agents: WorkAgents,
    pub model: String,
    pub backup_model: Option<String>,
    pub effort: EffortLevel,
    pub projects: IndexMap<String, ProjectConfig>,
}

impl Default for WorkConfig {
    fn default() -> Self {
        Self {
            usage: UsageThresholds::default(),
            parallel_agents: 4,
            few_agents: 2,
            worktrees: WorktreeMode::default(),
            save_minutes: 3,
            run_minutes: 30,
            release_time: "18:00".to_owned(),
            owner_chat: OwnerChatConfig::default(),
            agents: WorkAgents::default(),
            model: "fable".to_owned(),
            backup_model: Some("opus".to_owned()),
            effort: EffortLevel::Xhigh,
            projects: IndexMap::new(),
        }
    }
}
